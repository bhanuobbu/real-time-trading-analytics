import { NextApiRequest, NextApiResponse } from "next";

export default async function handler(req: NextApiRequest, res: NextApiResponse) {
  res.writeHead(200, {
    "Content-Type": "text/event-stream",
    "Cache-Control": "no-cache",
    "Connection": "keep-alive",
  });

  setInterval(() => {
    const msg = JSON.stringify({ time: new Date().toLocaleTimeString(), rsi: Math.random() * 100 });
    res.write(`data: ${msg}\n\n`);
  }, 2000);
}
