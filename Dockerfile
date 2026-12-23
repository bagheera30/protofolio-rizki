FROM oven/bun:1-alpine AS build
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile
COPY . .
# VITE_* ditanam saat build dan terlihat publik. EMAIL_* hanya diberikan saat docker run.
ARG VITE_URL_PROFILE
ARG VITE_URL_DOWNLOAD_CV
RUN bun run build && bun build server.js --target=bun --outfile=out/server.js

FROM oven/bun:1-alpine
WORKDIR /app
ENV NODE_ENV=production
COPY --from=build /app/out/server.js ./
COPY --from=build /app/dist ./dist
USER bun
EXPOSE 3000
CMD ["bun", "server.js"]
