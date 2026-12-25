// This small demo accepts plain text only. Never parse typed HTML.
const notebook = document.querySelector('.notebook');
const draft = document.querySelector('#draft');
const proof = document.querySelector('#proof');
const count = document.querySelector('#count');

function inline(parent, text) {
  const emphasis = /([*]{1,2})([^*]+?)\1/g;
  let start = 0;
  for (const match of text.matchAll(emphasis)) {
    parent.append(text.slice(start, match.index));
    const element = document.createElement(match[1].length === 2 ? 'strong' : 'em');
    element.textContent = match[2];
    parent.append(element);
    start = match.index + match[0].length;
  }
  parent.append(text.slice(start));
}

function updateCount() {
  const words = draft.value.replace(/^ *(?:- \[[ xX]\]|#{1,3}|>) +/gm, '').match(/\S+/g)?.length ?? 0;
  count.textContent = words + (words === 1 ? ' word' : ' words');
}

function updateTasks() {
  const total = proof.querySelectorAll('input').length;
  const done = proof.querySelectorAll(':checked').length;
  const progress = document.querySelector('.completion');
  progress.hidden = total === 0;
  if (!total) return;
  progress.style.setProperty('--fraction', done / total);
  document.querySelector('#tasks').textContent = done + ' of ' + total + ' done';
}

function renderNote() {
  const content = document.createDocumentFragment();
  let nextLine = 0;
  draft.value.split('\n').forEach(line => {
    const offset = nextLine;
    nextLine += line.length + 1;
    if (!line.trim()) return;
    const task = /^- \[([ xX])\] (.*)/.exec(line);
    const title = /^(#{1,3}) (.*)/.exec(line);
    if (task) {
      const row = document.createElement('label');
      const box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = task[1] !== ' ';
      const text = document.createElement('span');
      inline(text, task[2]);
      box.addEventListener('change', () => {
        draft.setRangeText(box.checked ? 'x' : ' ', offset + 3, offset + 4, 'preserve');
        updateTasks();
      });
      row.append(box, text);
      content.append(row);
    } else {
      const block = document.createElement(title ? 'h' + (title[1].length + 1) :
        line.startsWith('> ') ? 'blockquote' : 'p');
      inline(block, title ? title[2] : line.replace(/^> /, ''));
      content.append(block);
    }
  });
  proof.replaceChildren(content);
  updateCount();
  updateTasks();
}

draft.addEventListener('input', renderNote);
document.querySelector('#reset').addEventListener('click', () => {
  draft.value = draft.defaultValue;
  renderNote();
  proof.scrollTop = draft.scrollTop = 0;
  draft.focus({preventScroll: true});
});
renderNote();
notebook.hidden = false;
document.querySelector('a[href="#demo"]').hidden = false;
