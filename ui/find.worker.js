import { searchText } from "./editing.js";
self.onmessage = ({ data }) => {
  try {
    self.postMessage(searchText(data));
  } catch (error) {
    self.postMessage({ error: error.message });
  }
};
