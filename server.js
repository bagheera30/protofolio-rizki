// Dipakai image Docker saja; di Vercel, api/ dijalankan langsung oleh platform.
import express from "express";
import path from "node:path";
import sendEmail from "./api/send-email.js";

const dist = path.resolve("dist");
const app = express();

app.all("/api/send-email", express.json(), sendEmail);
app.use("/api", (req, res) => res.status(404).json({ error: "Not found" }));
app.use(express.static(dist));
app.use((req, res) => res.sendFile("index.html", { root: dist }));

app.listen(process.env.PORT || 3000);
