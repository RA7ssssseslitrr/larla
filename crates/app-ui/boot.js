// Trunk would write this inside the HTML, and the content policy of the program does not allow scripts there.
import init from "./app-ui.js";

const page = document.documentElement;
const notice = document.getElementById("broken").content.firstElementChild;

// Until the program says which language it speaks, the one of the system.
const language = ["es", "pt-BR", "ja"].find((l) => navigator.language.startsWith(l.slice(0, 2)));
if (language) page.lang = language;

// `data-broken` is written here or by the program when it stops (`src/lib.rs`), and nothing of it answers after that.
new MutationObserver(() => {
  if (notice.isConnected) return;
  const said = notice.querySelector(`[lang="${page.lang}"]`) ?? notice.firstElementChild;
  notice.replaceChildren(said);
  notice.setAttribute("aria-label", said.querySelector("h1").textContent);
  document.body.append(notice);
  // Over any dialog that was open, which lets nothing outside it be pressed.
  notice.showModal();
}).observe(page, { attributeFilter: ["data-broken"] });
// Escape closes it, and there is nothing behind it that answers.
notice.addEventListener("close", () => notice.showModal());

for (const button of notice.querySelectorAll("button")) {
  button.addEventListener("click", () => {
    // What breaks twice in the same place would break there again: from the second time it begins at the home screen.
    const place = location.hash;
    if (sessionStorage.getItem("broken") === place) history.replaceState(null, "", "#/");
    sessionStorage.setItem("broken", place);
    location.reload();
  });
}

init({ module_or_path: new URL("./app-ui_bg.wasm", import.meta.url) }).catch((error) => {
  console.error(error);
  page.setAttribute("data-broken", "");
});
