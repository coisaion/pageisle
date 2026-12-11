import http from "node:http";

const port = 4789;
const remoteIndex = "http://rsproxy.cn/index/";

function send(res, status, body, contentType = "text/plain; charset=utf-8") {
  res.writeHead(status, {
    "content-type": contentType,
    "cache-control": "no-store"
  });
  res.end(body);
}

const server = http.createServer(async (request, response) => {
  try {
    const url = new URL(request.url ?? "/", `http://127.0.0.1:${port}`);

    if (url.pathname === "/index/config.json") {
      send(
        response,
        200,
        JSON.stringify({
          dl: `http://127.0.0.1:${port}/crates`,
          api: "https://rsproxy.cn"
        }),
        "application/json"
      );
      return;
    }

    if (url.pathname.startsWith("/index/")) {
      const remoteUrl = remoteIndex + url.pathname.slice("/index/".length);
      const upstream = await fetch(remoteUrl, { redirect: "follow" });
      const buffer = Buffer.from(await upstream.arrayBuffer());
      send(response, upstream.status, buffer, upstream.headers.get("content-type") || "text/plain");
      return;
    }

    if (url.pathname.startsWith("/crates/")) {
      const cratePath = url.pathname.slice("/crates/".length);
      const upstream = await fetch(`https://rsproxy.cn/api/v1/crates/${cratePath}`, {
        redirect: "follow"
      });
      const buffer = Buffer.from(await upstream.arrayBuffer());
      send(response, upstream.status, buffer, "application/octet-stream");
      return;
    }

    send(response, 404, "not found");
  } catch (error) {
    send(response, 502, error instanceof Error ? error.message : String(error));
  }
});

server.listen(port, "127.0.0.1", () => {
  console.log(`PageIsle cargo registry proxy listening on http://127.0.0.1:${port}`);
});
