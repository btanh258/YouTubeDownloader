const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");

const manifest = require("../extension/manifest.json");
assert.ok(manifest.content_scripts[0].matches.includes("*://*.youtube.com/*"));
let button;
let navigate;
const container = { prepend(element) { button = element; element.parentElement = this; } };
const window = { location: { pathname: "/" } };
const document = {
    getElementById: () => button,
    querySelector: () => container,
    createElement: () => ({ style: {}, remove() { button = undefined; } }),
    addEventListener(event, handler) {
        if (event === "yt-navigate-finish") navigate = handler;
    }
};
vm.runInNewContext(fs.readFileSync("extension/content.js", "utf8"),
    { document, window, setInterval() {} });
assert.equal(button, undefined);
window.location.pathname = "/watch";
navigate();
assert.equal(button.id, "btn-yt-dl-custom");
const first = button;
navigate();
assert.equal(button, first);
window.location.pathname = "/feed/subscriptions";
navigate();
assert.equal(button, undefined);
