const fs=require('node:fs'),assert=require('node:assert/strict');
const version=JSON.parse(fs.readFileSync('package.json')).version;
const tauri=JSON.parse(fs.readFileSync('src-tauri/tauri.conf.json')).version;
const cargo=fs.readFileSync('src-tauri/Cargo.toml','utf8').match(/^version\s*=\s*"([^"]+)"/m)[1];
const lock=fs.readFileSync('src-tauri/Cargo.lock','utf8').match(/name = "pinora_studio"\r?\nversion = "([^"]+)"/)[1];
for(const [name,value] of Object.entries({tauri,cargo,lock}))assert.equal(value,version,name+' version drift');
console.log('Studio versions agree: '+version+' (package authority, Tauri, Cargo, lock)');
