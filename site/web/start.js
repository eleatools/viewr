import init from "./viewr-site.js";

// The page for Actions uses these keys, which browsers have for their search bar and their bookmarks.
addEventListener("keydown", (event) => {
  const command = (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey;
  if (command && ["k", "b"].includes(event.key.toLowerCase())) event.preventDefault();
}, true);

try {
  await init();
} catch (problem) {
  console.error(problem);
  document.getElementById("state").textContent = "The components could not be loaded. Reload the page, or try another browser.";
}
