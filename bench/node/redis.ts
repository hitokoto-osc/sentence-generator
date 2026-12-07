import { createConnection } from "node:net";
import { once } from "node:events";
import type { Sentence } from "../../bindings/typescript/bundle.ts";
function command(...values: string[]) {
  return Buffer.concat([
    Buffer.from(`*${values.length}\r\n`),
    ...values.flatMap((v) => [
      Buffer.from(`$${Buffer.byteLength(v)}\r\n`),
      Buffer.from(v),
      Buffer.from("\r\n"),
    ]),
  ]);
}
export async function connectRedis() {
  const socket = createConnection({ host: "127.0.0.1", port: 16379 });
  await once(socket, "connect");
  let buffered = "";
  const pending: Array<{ resolve: () => void; reject: (e: Error) => void }> =
    [];
  socket.on("data", (chunk) => {
    buffered += chunk.toString();
    while (buffered.includes("\r\n")) {
      const end = buffered.indexOf("\r\n");
      const line = buffered.slice(0, end);
      buffered = buffered.slice(end + 2);
      const p = pending.shift();
      if (!p) throw Error("unexpected Redis response");
      if (line.startsWith("-")) p.reject(Error(line));
      else p.resolve();
    }
  });
  const send = (...values: string[]) =>
    new Promise<void>((resolve, reject) => {
      pending.push({ resolve, reject });
      socket.write(command(...values));
    });
  const prefix = "bundle-parser-bench:" + process.pid + ":" + Date.now() + ":";
  return {
    write: (row: Sentence) =>
      Promise.all([
        send(
          "SET",
          prefix + "hitokoto:sentence:" + row.uuid,
          JSON.stringify(row),
        ),
        send(
          "ZADD",
          prefix + "hitokoto:sentences:" + row.type,
          String(row.id),
          row.uuid,
        ),
      ]),
    close: () => socket.end(),
  };
}
