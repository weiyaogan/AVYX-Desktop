const fs = require('fs');
const content = fs.readFileSync('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/commands.rs', 'utf8').split('\n');
for (let i = 439; i < 470 && i < content.length; i++) {
    console.log(`${i+1}: ${content[i]}`);
}