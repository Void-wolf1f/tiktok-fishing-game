import { ControlEvent, TikTokLiveConnection, WebcastEvent } from "tiktok-live-connector";
import { readFile } from "node:fs/promises";
import { parseChatCommand } from "./command-parser.js";
const config=JSON.parse(await readFile(new URL("../../config/game.json",import.meta.url),"utf8"));
const username=String(config.tiktok?.username??"").replace(/^@/,"").trim();
if(!username)throw new Error("Missing config.tiktok.username in config/game.json");
const connection=new TikTokLiveConnection(username,{enableExtendedGiftInfo:true});
const controlUrl=(process.env.FISHING_CONTROL_URL??"http://127.0.0.1:8787").replace(/\/$/,"");
let roomLikes=0;
function emit(type,payload={}){process.stdout.write(JSON.stringify({type,receivedAt:new Date().toISOString(),...payload})+"\n");}
function playerFrom(event){const u=event?.user??{};const id=u.id??u.secUid??u.uniqueId??u.displayId;return{playerId:id==null?null:String(id),nickname:u.nickname??u.uniqueId??u.displayId??"TikTok viewer",uniqueId:u.uniqueId??u.displayId??null};}
async function sendGameEvent(payload){try{const r=await fetch(controlUrl+"/api/event",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(payload)});if(!r.ok)throw new Error("HTTP "+r.status+" "+await r.text());emit("control_event_forwarded",{event:payload.type});}catch(e){emit("control_event_failed",{event:payload.type,error:e instanceof Error?e.message:String(e)});}}
connection.on(ControlEvent.ERROR,({info,exception}={})=>emit("connector_error",{info:info??"TikTok connector error",error:exception instanceof Error?exception.message:String(exception??"")}));
connection.on(ControlEvent.DISCONNECTED,()=>emit("live_disconnected",{username}));
connection.on(WebcastEvent.CHAT,event=>{const parsed=parseChatCommand(event.content??"");if(!parsed)return;const p=playerFrom(event);if(!p.playerId)return;emit("chat_command",{command:parsed.type,rawCommand:parsed.command,player:p});void sendGameEvent({type:"join",player_id:p.playerId,display_name:p.nickname});});
connection.on(WebcastEvent.GIFT,event=>{const p=playerFrom(event);const giftId=event.giftId??event.gift?.id;if(!p.playerId||giftId==null||event.repeatEnd===false)return;const units=Math.max(1,Number(event.repeatCount??1)||1);emit("gift_event",{player:p,giftId:String(giftId),units});void sendGameEvent({type:"gift",player_id:p.playerId,gift_id:String(giftId),units});});
if(WebcastEvent.LIKE)connection.on(WebcastEvent.LIKE,event=>{const p=playerFrom(event);const delta=Math.max(1,Number(event.likeCount??event.count??1)||1);roomLikes=Math.max(roomLikes+delta,Number(event.totalLikeCount??0)||0);emit("like_event",{player:p,delta,roomLikes});void sendGameEvent({type:"room_like",total_likes:roomLikes});});
if(WebcastEvent.FOLLOW)connection.on(WebcastEvent.FOLLOW,event=>{const p=playerFrom(event);emit("follow_event",{player:p});void sendGameEvent({type:"follow",player_id:"*"});});
if(WebcastEvent.SHARE)connection.on(WebcastEvent.SHARE,event=>{const p=playerFrom(event);emit("share_event",{player:p});void sendGameEvent({type:"share",player_id:"*"});});
emit("connector_starting",{username,controlUrl});
try{const state=await connection.connect();emit("connector_connected",{username,roomId:state.roomId});try{const gifts=await connection.fetchAvailableGifts();const catalog=(Array.isArray(gifts)?gifts:[]).map(g=>({id:String(g.id??g.gift_id??""),name:String(g.name??g.giftName??""),diamond_count:Number(g.diamond_count??g.diamondCount??0)||0,image_url:String(g.image?.url_list?.[0]??g.image?.url?.[0]??g.icon?.url_list?.[0]??"")})).filter(g=>g.id);const response=await fetch(controlUrl+"/api/gifts/catalog",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(catalog)});if(!response.ok)throw new Error("catalog HTTP "+response.status);emit("gift_catalog_loaded",{count:catalog.length});}catch(e){emit("gift_catalog_failed",{error:e instanceof Error?e.message:String(e)});}}catch(e){emit("connector_failed",{username,error:e instanceof Error?e.message:String(e)});process.exitCode=1;}
async function shutdown(signal){emit("connector_stopping",{signal});try{await connection.disconnect();}finally{process.exit(0);}}
process.once("SIGINT",()=>void shutdown("SIGINT"));process.once("SIGTERM",()=>void shutdown("SIGTERM"));
