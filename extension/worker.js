"use strict";
importScripts("common.js");
chrome.runtime.onInstalled.addListener(() => {
    chrome.contextMenus.removeAll(() => {
        chrome.contextMenus.create({
            id: "send-link",
            title: "Tải bằng YouTube Downloader",
            contexts: ["link"],
            targetUrlPatterns: ["*://*.youtube.com/watch?*", "*://*.youtube.com/live/*",
                "*://*.youtube.com/playlist?*", "*://*.youtube.com/shorts/*", "*://youtu.be/*"]
        });
    });
});
chrome.contextMenus.onClicked.addListener(async (info, tab) => {
    if (info.menuItemId !== "send-link" || !YTDL.media(info.linkUrl)) return;
    try {
        const ok = await chrome.tabs.sendMessage(tab.id, { type: "link", href: info.linkUrl });
        if (ok) return;
    } catch { /* Other sites do not have a YouTube content script. */ }
    // Outside YouTube, use our own page for the confirmation click.
    const url = chrome.runtime.getURL("popup.html") + "?link=" + encodeURIComponent(info.linkUrl);
    await chrome.windows.create({ url, type: "popup", width: 400, height: 560 });
});
chrome.runtime.onMessage.addListener((msg, sender) => {
    if (msg.type === "settings" && sender.id === chrome.runtime.id) {
        chrome.windows.create({ url: chrome.runtime.getURL("popup.html?settings"),
            type: "popup", width: 400, height: 475 });
    }
});
