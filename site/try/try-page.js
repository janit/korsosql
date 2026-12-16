import { EXAMPLES } from "./examples.js";
import { setStatus, startEngine } from "./engine.js";

const $ = (id) => document.getElementById(id);

main().catch((error) => {
  setStatus(`Ei lähteny käyntiin: `, "bad");
  console.error(error);
});

async function main() {
  const editor = $("korso-editor");
  renderExamples(editor);
  const app = await startEngine();
  const run = () => app.run(editor.value, $("korso-results"));
  $("korso-run").addEventListener("click", run);
  editor.addEventListener("keydown", (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
      event.preventDefault();
      run();
    }
  });
  $("korso-reset").addEventListener("click", () => app.rebuild("Kanta ladattiin uusiks."));
  $("korso-token").value = localStorage.getItem("korsosql-writer-token") || "";
  $("korso-token-save").addEventListener("click", () => {
    const token = $("korso-token").value.trim();
    if (token) {
      localStorage.setItem("korsosql-writer-token", token);
    } else {
      localStorage.removeItem("korsosql-writer-token");
    }
    app.sync.reconnect();
  });
}

function renderExamples(editor) {
  const picker = $("korso-example-picker");
  EXAMPLES.forEach((example, index) => picker.append(new Option(example.title, String(index))));
  picker.addEventListener("change", () => {
    editor.value = EXAMPLES[Number(picker.value)].korso;
  });
  const list = $("korso-examples");
  for (const example of EXAMPLES) {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = example.title;
    button.addEventListener("click", () => {
      editor.value = example.korso;
      editor.focus();
    });
    list.append(button);
  }
  editor.value = EXAMPLES[0].korso;
}
