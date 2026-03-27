// Simple HTTPS proxy for MarkClaw
const https = require('https');
const http = require('http');
const fs = require('fs');

const options = {
  key: fs.readFileSync('./certs/key.pem'),
  cert: fs.readFileSync('./certs/cert.pem')
};

const server = https.createServer(options, (req, res) => {
  const proxy = http.request({
    hostname: 'localhost',
    port: 8090,
    path: req.url,
    method: req.method,
    headers: req.headers
  }, (proxyRes) => {
    res.writeHead(proxyRes.statusCode, proxyRes.headers);
    proxyRes.pipe(res, { end: true });
  });
  
  req.pipe(proxy, { end: true });
});

server.listen(8443, () => {
  console.log('MarkClaw HTTPS proxy running on https://localhost:8443');
});