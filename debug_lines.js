const fs = require('fs');
const content = fs.readFileSync('C:/Users/mk.gan/Documents/Projects/AVYX-Desktop/src-tauri/src/commands.rs', 'r').split('\n');
// Print lines around trigger_investigation (around line 428)
for (let i = 419; i < 440 && i < content.length; i++) {
    console.log(`${i+1}: ${content[i]}`);
}