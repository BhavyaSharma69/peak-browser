// Takes the ads out of YouTube videos. They come from the same servers as the
// videos, so a block list cannot stop them. YouTube sends its player a list of
// ads to show; this removes that list before the page reads it.
//
// The `strip`, `clean` and hook functions are from Gunwale (src/video_ads.rs),
// Copyright (c) 2026 The Gunwale Contributors, MIT License.
// See THIRD-PARTY-NOTICES.md.
(function () { "use strict";
if (!/^(www\.|m\.|music\.)?youtube(-nocookie)?\.com$/.test(location.hostname || String(self.origin).replace(/^[a-z]+:\/\/|:\d+$/g, ""))) return;
function strip(video){if(!video||typeof video!=="object")return;
["adPlacements","adSlots","playerAds"].forEach(function(list){if(Array.isArray(video[list]))delete video[list];});
if(typeof video.adBreakHeartbeatParams==="string")delete video.adBreakHeartbeatParams;}
function ahead(way){["watchEndpoint","reelWatchEndpoint"].forEach(function(kind){var to=way&&way[kind];
if(to&&to.unserializedPrefetchData)strip(to.unserializedPrefetchData.playerResponse);});}
function isAd(entry){var reel=entry&&entry.command&&entry.command.reelWatchEndpoint;
return!!(reel&&reel.adClientParams&&reel.adClientParams.isAd===true);}
function clean(data){try{
if(Array.isArray(data))data.forEach(function(part){if(part&&part.playerResponse)clean(part);});
else if(data&&typeof data==="object"){strip(data);strip(data.playerResponse);ahead(data.endpoint);
if(Array.isArray(data.entries)){if(data.entries.some(isAd))data.entries=data.entries.filter(function(entry){return!isAd(entry);});
data.entries.forEach(function(entry){ahead(entry&&entry.command);});}}
}catch(_){}return data;}
["ytInitialPlayerResponse","ytInitialReelWatchSequenceResponse"].forEach(function(name){var value;
Object.defineProperty(window,name,{configurable:true,enumerable:true,get:function(){return value;},set:function(data){value=clean(data);}});});
JSON.parse=new Proxy(JSON.parse,{apply:function(parse,self,args){return clean(Reflect.apply(parse,self,args));}});
Response.prototype.json=new Proxy(Response.prototype.json,{apply:function(json,self,args){return Reflect.apply(json,self,args).then(clean);}});
var asked=XMLHttpRequest.prototype,answer=Object.getOwnPropertyDescriptor(asked,"response"),read=answer.get;
answer.get=function(){var data=read.call(this);return this.responseType==="json"?clean(data):data;};
Object.defineProperty(asked,"response",answer);
})();
