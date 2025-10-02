import { useState, useEffect } from "react";
import { LineChart, Line, CartesianGrid, XAxis, YAxis, Tooltip } from "recharts";

export default function Home() {
  const [data, setData] = useState<any[]>([]);

  useEffect(() => {
    const eventSource = new EventSource("/api/sse");
    eventSource.onmessage = (e) => {
      setData((prev) => [...prev.slice(-50), JSON.parse(e.data)]);
    };
    return () => eventSource.close();
  }, []);

  return (
    <div style={{ padding: 20 }}>
      <h1>📊 Real-Time Trading Dashboard</h1>
      <LineChart width={800} height={400} data={data}>
        <Line type="monotone" dataKey="rsi" stroke="#8884d8" />
        <CartesianGrid stroke="#ccc" />
        <XAxis dataKey="time" />
        <YAxis />
        <Tooltip />
      </LineChart>
    </div>
  );
}
