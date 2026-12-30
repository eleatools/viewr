import init from "./viewr-site.js";

try {
  await init();
} catch (problem) {
  console.error(problem);
  document.getElementById("state").textContent = "The components could not be loaded. Reload the page, or try another browser.";
}
