const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const manifest = require("../extension/manifest.json");
const scripts = manifest.content_scripts[0];
assert.ok(scripts.matches.includes("*://*.youtube.com/*"));
for (const file of [...scripts.js, manifest.background.service_worker, "popup.js"]) {
    new vm.Script(fs.readFileSync("extension/" + file, "utf8"), {filename:file});
}

const events = {};
const location = new URL("https://www.youtube.com/");
let observer, watching = false, queued, toolbar, reels = [];
let sent = [];
class Element {
    constructor(name) {
        this.name = name;
        this.dataset = {};
        this.children = [];
        this.style = {};
    }
    setAttribute(k,v) { this[k] = v; }
    addEventListener(k,v) { this[k] = v; }
    attachShadow() { return this.shadowRoot = new Element("shadow"); }
    append(...els) { this.children.push(...els); }
    prepend(el) { el.remove(); el.parentElement = this; this.children.unshift(el); }
    remove() {
        if (!this.parentElement) return;
        this.parentElement.children = this.parentElement.children.filter(e => e !== this);
        this.parentElement = null;
    }
    get isConnected() { return !!this.parentElement?.live; }
    getClientRects() { return this.live && !this.hidden ? [1] : []; }
    closest() { return null; }
    getBoundingClientRect() { return {top:this.top,width:50,height:200}; }
    click() { sent.push(this.href); }
}
const body = new Element("body");
const hidden = Object.assign(new Element(), {live:true, hidden:true});
const listen = (name,fn) => { events[name] = fn; };
const doc = {
    body, hidden:false, addEventListener:listen,
    querySelectorAll(selector) {
        if (selector.startsWith("ytd-shorts ")) return reels;
        return selector === "#top-level-buttons-computed" && toolbar ? [hidden,toolbar] : [];
    },
    createElement:n => new Element(n),
    createElementNS:(_,n) => new Element(n)
};
const context = vm.createContext({
    URL, URLSearchParams, location, document:doc, window:{addEventListener:listen}, innerHeight:850,
    MutationObserver:class {
        constructor(cb) { observer = cb; }
        observe() { watching = true; }
        disconnect() { watching = false; }
    },
    requestAnimationFrame:cb => { queued = cb; return 1; },
    chrome:{
        storage:{local:{get:async d=>d},onChanged:{addListener(){}}},
        runtime:{id:"test",onMessage:{addListener(){}}}
    }
});
function frame() { const fn = queued; queued = null; fn?.(); }
function navigate(path) {
    location.href = new URL(path,location).href;
    events["yt-navigate-finish"]();
    frame();
}
vm.runInContext('const YTDL_PAIR = "test-pair"',context);
for (const name of ["common.js","content.js"]) vm.runInContext(fs.readFileSync("extension/"+name,"utf8"),context);
const api = vm.runInContext("YTDL",context);
const watch = "/watch?v=jNQXAC9IVRw&list=PL_01&index=2";
const item = api.media(watch);
const opts = {format:"mp3",height:"720",quick:true};
assert.equal(api.uri(item,opts),"ytdl://send/?video=jNQXAC9IVRw&format=mp3&height=720&quick=test-pair");
assert.equal(api.uri(item,opts,true),"ytdl://send/?list=PL_01&format=mp3&height=720");
assert.equal(api.uri(api.media("/playlist?list=PL_01"),opts),"ytdl://send/?list=PL_01&format=mp3&height=720");
assert.equal(api.uri(item,{}),"ytdl://send/?video=jNQXAC9IVRw&format=mp4");
for (const link of ["https://youtu.be/jNQXAC9IVRw","/live/jNQXAC9IVRw","/shorts/jNQXAC9IVRw"])
    assert.equal(api.media(link).video,"jNQXAC9IVRw");
for (const link of ["https://notyoutube.com"+watch,"https://youtube.com.invalid"+watch,"/watch?v=bad","javascript:alert(1)"])
    assert.equal(api.media(link),null);
assert.ok(api.launch(item,opts));
assert.equal(api.launch(item,opts),false);
assert.equal(sent.length,1);

// Home -> watch before YouTube has created the toolbar, then replace it in-place.
frame();
assert.equal(watching,false);
navigate(watch);
assert.equal(watching,true);
toolbar = Object.assign(new Element(),{live:true});
observer([{addedNodes:[]}]);
frame();
const first = toolbar.children[0];
assert.equal(first.id,"btn-yt-dl-custom");
assert.equal(hidden.children.length,0);
navigate(watch);
assert.deepEqual(toolbar.children,[first]);
toolbar.live = false;
toolbar = Object.assign(new Element(),{live:true});
observer([{addedNodes:[]}]);
frame();
assert.deepEqual(toolbar.children,[first]);
doc.hidden = true;
events.visibilitychange();
assert.equal(watching,false);
doc.hidden = false;
events.visibilitychange();
frame();
assert.equal(watching,true);
reels = [Object.assign(new Element(),{top:-510}),Object.assign(new Element(),{top:120})];
navigate("/shorts/jNQXAC9IVRw");
assert.equal(toolbar.children.length,0);
assert.equal(reels[1].children.length,1);
reels[1].top = 1200;
reels[0].top = 100;
events.scrollend();
frame();
assert.equal(reels[0].children.length,1);
assert.equal(reels[1].children.length,0);
navigate("/");
assert.equal(reels[0].children.length,0);
assert.equal(watching,false);
console.log("Extension navigation, request routing and duplicate prevention OK");
