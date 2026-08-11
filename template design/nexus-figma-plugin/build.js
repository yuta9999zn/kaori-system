/* Build code.js = assets + icons + lib + main  */
const fs = require('fs');
const path = require('path');

const dir = __dirname;
const b64 = (p) => fs.readFileSync(path.join(dir, 'assets', p)).toString('base64');

const assets = {
  map: b64('map.png'),
  wave: b64('wave.png'),
  avatar: b64('avatar.png'),
  mapLight: b64('map_light.png'),
  waveLight: b64('wave_light.png'),
  reference: b64('reference.jpg')
};

const parts = [
  '/* AUTO-GENERATED — chinh sua trong src/ roi chay: node build.js */\n',
  'var ASSETS = ' + JSON.stringify(assets) + ';\n',
  fs.readFileSync(path.join(dir, 'src', 'icons.js'), 'utf8'),
  fs.readFileSync(path.join(dir, 'src', 'chart-data.js'), 'utf8'),
  fs.readFileSync(path.join(dir, 'src', 'theme-light.js'), 'utf8'),
  fs.readFileSync(path.join(dir, 'src', 'lib.js'), 'utf8'),
  fs.readFileSync(path.join(dir, 'src', 'main.js'), 'utf8')
];

fs.writeFileSync(path.join(dir, 'code.js'), parts.join('\n'));
console.log('code.js written:', (fs.statSync(path.join(dir, 'code.js')).size / 1024).toFixed(0) + ' KB');
