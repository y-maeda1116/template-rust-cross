import { invoke } from "@tauri-apps/api/core";

// Rust 側の myapp_core::Greeting と同じ形
interface Greeting {
  name: string;
  message: string;
}

const form = document.querySelector<HTMLFormElement>("#greet-form");
const input = document.querySelector<HTMLInputElement>("#name");
const result = document.querySelector<HTMLParagraphElement>("#result");

form?.addEventListener("submit", (event) => {
  event.preventDefault();
  if (!input || !result) return;

  invoke<Greeting>("greet", { name: input.value })
    .then((greeting) => {
      result.dataset.state = "ok";
      // 入力値を含むため innerHTML は使わない
      result.textContent = greeting.message;
    })
    .catch((error: unknown) => {
      result.dataset.state = "error";
      result.textContent = String(error);
    });
});
