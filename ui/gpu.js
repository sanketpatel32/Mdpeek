// A single WebGPU pipeline draws the document texture and instanced terminal
// glyphs. The atlas is rasterized with the platform font for Unicode fallback.
const shader = `
struct Vertex {
 @builtin(position) pos:vec4f,
 @location(0) uv:vec2f,
 @location(1) tint:vec4f
};
@vertex fn vs(@builtin(vertex_index) i:u32, @location(0) box:vec4f,
 @location(1) tile:vec4f, @location(2) tint:vec4f)-> Vertex {
 let point = array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(0,1),vec2f(0,1),vec2f(1,0),vec2f(1,1))[i];
 let p=box.xy+box.zw*point;
 return Vertex(vec4f(p.x*2-1,1-p.y*2,0,1),tile.xy+tile.zw*point,tint);
}
@group(0) @binding(0) var samp:sampler;
@group(0) @binding(1) var atlas:texture_2d<f32>;
@fragment fn fs(v:Vertex)->@location(0) vec4f {
 return textureSample(atlas,samp,v.uv)*v.tint;
}`;
async function init() {
  const adapter = await navigator.gpu?.requestAdapter();
  if (!adapter) return;
  const device = await adapter.requestDevice();
  const format = navigator.gpu.getPreferredCanvasFormat();
  const module = device.createShaderModule({ code: shader });
  const pipeline = await device.createRenderPipelineAsync({
    layout: "auto",
    vertex: {
      module,
      entryPoint: "vs",
      buffers: [
        {
          arrayStride: 48,
          stepMode: "instance",
          attributes: [0, 1, 2].map((i) => ({
            shaderLocation: i,
            offset: i * 16,
            format: "float32x4",
          })),
        },
      ],
    },
    fragment: {
      module,
      entryPoint: "fs",
      targets: [
        {
          format,
          blend: {
            color: { srcFactor: "one", dstFactor: "one-minus-src-alpha" },
            alpha: { srcFactor: "one", dstFactor: "one-minus-src-alpha" },
          },
        },
      ],
    },
  });
  return {
    device,
    format,
    pipeline,
    sampler: device.createSampler({ magFilter: "linear", minFilter: "linear" }),
  };
}
const ready = init().catch(() => null);
const rgb = (n) => [
  ((n >> 16) & 255) / 255,
  ((n >> 8) & 255) / 255,
  (n & 255) / 255,
  1,
];
const css = (n) => "#" + n.toString(16).padStart(6, "0");
export async function surface(canvas) {
  const gpu = await ready;
  const context = gpu && canvas.getContext("webgpu");
  let buffer, texture, source, group;
  if (context) {
    const { device, format } = gpu;
    context.configure({ device, format, alphaMode: "premultiplied" });
  }
  canvas.dataset.renderer = context ? "WebGPU" : "Canvas";
  const release = () => {
    texture?.destroy();
    buffer?.destroy();
    source = texture = buffer = null;
  };
  function draw(image, instances, dirty = true) {
    const { device, pipeline, sampler } = gpu;
    if (source !== image) {
      texture?.destroy();
      texture = device.createTexture({
        size: [image.width, image.height],
        format: "rgba8unorm",
        usage:
          GPUTextureUsage.TEXTURE_BINDING |
          GPUTextureUsage.COPY_DST |
          GPUTextureUsage.RENDER_ATTACHMENT,
      });
      source = image;
      group = device.createBindGroup({
        layout: pipeline.getBindGroupLayout(0),
        entries: [
          { binding: 0, resource: sampler },
          { binding: 1, resource: texture.createView() },
        ],
      });
      dirty = true;
    }
    if (dirty)
      device.queue.copyExternalImageToTexture(
        { source: image },
        { texture, premultipliedAlpha: true },
        [image.width, image.height],
      );
    const data = new Float32Array(instances);
    if (!buffer || buffer.size < data.byteLength) {
      buffer?.destroy();
      buffer = device.createBuffer({
        size: Math.max(48, data.byteLength),
        usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
      });
    }
    if (data.length) device.queue.writeBuffer(buffer, 0, data);
    const encoder = device.createCommandEncoder();
    const pass = encoder.beginRenderPass({
      colorAttachments: [
        {
          view: context.getCurrentTexture().createView(),
          loadOp: "clear",
          storeOp: "store",
          clearValue: { r: 0, g: 0, b: 0, a: 0 },
        },
      ],
    });
    pass.setPipeline(pipeline);
    pass.setVertexBuffer(0, buffer);
    pass.setBindGroup(0, group);
    pass.draw(6, data.length / 12);
    pass.end();
    device.queue.submit([encoder.finish()]);
  }
  const atlas = document.createElement("canvas");
  const glyphs = new Map();
  function terminal(frame) {
    const width = canvas.width / 2,
      height = canvas.height / 2;
    const ctx = context ? null : canvas.getContext("2d");
    ctx?.clearRect(0, 0, width * 2, height * 2);
    const boxes = [],
      letters = [];
    if (!atlas.width || atlas.width !== 2048 || glyphs.size > 1500) {
      atlas.width = 2048;
      atlas.height = 2048;
      glyphs.clear();
    }
    const a = atlas.getContext("2d");
    let changed = false;
    function rect(x, y, w, h, color) {
      if (ctx) {
        ctx.fillStyle = css(color);
        ctx.fillRect(x * 2, y * 2, w * 2, h * 2);
      } else
        boxes.push(
          x / width,
          y / height,
          w / width,
          h / height,
          0.0005,
          0.0005,
          0,
          0,
          ...rgb(color),
        );
    }
    a.fillStyle = "white";
    a.fillRect(0, 0, 4, 4);
    for (const [col, row, char, fg, bg, style] of frame.cells) {
      const x = col * 8,
        y = row * 18;
      if (bg !== 0x15191f) rect(x, y, 8, 18, bg);
      if (style & 4) rect(x, y + 16, 8, 1, fg);
      if (!char || char === " ") continue;
      const font =
        (style & 1 ? "bold " : "") +
        (style & 2 ? "italic " : "") +
        "26px Consolas, monospace";
      if (ctx) {
        ctx.fillStyle = css(fg);
        ctx.font = font;
        ctx.fillText(char, x * 2, y * 2 + 27);
        continue;
      }
      const key = (style & 3) + char;
      let uv = glyphs.get(key);
      if (!uv) {
        if (glyphs.size >= 2750) {
          glyphs.clear();
          return fallbackFrame(frame);
        }
        const i = glyphs.size + 1,
          u = (i % 51) * 40,
          v = Math.floor(i / 51) * 36;
        a.font = font;
        a.fillText(char, u, v + 27, 36);
        uv = [u / 2048, v / 2048, 38 / 2048, 36 / 2048];
        glyphs.set(key, uv);
        changed = true;
      }
      letters.push(
        x / width,
        y / height,
        19 / width,
        18 / height,
        ...uv,
        ...rgb(fg),
      );
    }
    if (frame.cursor && !frame.exited) {
      const [x, y, shape] = frame.cursor;
      if (shape === "Bar") rect(x * 8, y * 18, 1.5, 18, 0x99c4ff);
      else {
        rect(x * 8, y * 18 + 16, 8, 2, 0x99c4ff);
        if (shape !== "Underline") {
          rect(x * 8, y * 18, 8, 1, 0x99c4ff);
          rect(x * 8, y * 18, 1, 18, 0x99c4ff);
          rect(x * 8 + 7, y * 18, 1, 18, 0x99c4ff);
        }
      }
    }
    if (context) draw(atlas, boxes.concat(letters), changed);
  }
  function fallbackFrame(frame) {
    const copy = document.createElement("canvas");
    copy.width = canvas.width;
    copy.height = canvas.height;
    const c = copy.getContext("2d");
    for (const [x, y, ch, fg, bg, flags] of frame.cells) {
      c.fillStyle = css(bg);
      c.fillRect(x * 16, y * 36, 16, 36);
      c.fillStyle = css(fg);
      c.font = (flags & 1 ? "bold " : "") + "26px monospace";
      c.fillText(ch, x * 16, y * 36 + 27);
    }
    draw(copy, [0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1]);
  }
  function image(bitmap) {
    canvas.width = bitmap.width;
    canvas.height = bitmap.height;
    if (context) draw(bitmap, [0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1]);
    else canvas.getContext("2d").drawImage(bitmap, 0, 0);
  }
  return { image, terminal, release };
}
