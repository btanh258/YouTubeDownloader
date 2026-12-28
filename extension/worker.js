"use strict";
importScripts("common.js");
const pages = ["*://*.youtube.com/watch?*", "*://*.youtube.com/live/*",
    "*://*.youtube.com/playlist?*", "*://*.youtube.com/shorts/*"];
const menuItems = [
    { id: "send-link", contexts: ["link"], targetUrlPatterns: [...pages, "*://*.youtu.be/*"] },
    { id: "send-page", contexts: ["page", "video"], documentUrlPatterns: pages }
];

// Repair missing native menu entries without removing working ones first.
let registering;
function ensureMenus() {
    if (!registering) {
        registering = Promise.all(menuItems.map(async ({ id, ...options }) => {
            const props = { title: "Tải bằng YouTube Downloader", ...options };
            try {
                await chrome.contextMenus.update(id, props);
            } catch {
                await new Promise((resolve, reject) => {
                    chrome.contextMenus.create({ id, ...props }, () => {
                        const error = chrome.runtime.lastError;
                        if (error) reject(new Error(error.message));
                        else resolve();
                    });
                });
            }
        })).catch(error => console.error("Không tạo được menu YouTube Downloader", error))
            .finally(() => { registering = null; });
    }
    return registering;
}
chrome.runtime.onInstalled.addListener(ensureMenus);
chrome.runtime.onStartup.addListener(ensureMenus);
chrome.contextMenus.onClicked.addListener(async (info, tab) => {
    const href = info.menuItemId === "send-link" ? info.linkUrl :
        info.menuItemId === "send-page" ? info.pageUrl : null;
    if (!href || !YTDL.media(href)) return;
    try {
        const ok = await chrome.tabs.sendMessage(tab.id, { type: "link", href }, { frameId: 0 });
        if (ok) return;
    } catch { /* Other sites do not have a YouTube content script. */ }
    // Outside YouTube, use our own page for the confirmation click.
    const url = chrome.runtime.getURL("popup.html") + "?link=" + encodeURIComponent(href);
    await chrome.windows.create({ url, type: "popup", width: 400, height: 560 });
});
chrome.runtime.onMessage.addListener((msg, sender) => {
    if (sender.id !== chrome.runtime.id) return;
    if (msg.type === "ensure-menus") return ensureMenus();
    if (msg.type === "settings") {
        chrome.windows.create({ url: chrome.runtime.getURL("popup.html?settings"),
            type: "popup", width: 400, height: 475 });
    }
});
