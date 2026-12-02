/** @type {import('next').NextConfig} */
const nextConfig = {
  // Tailwind CSS v4 is compiled by this Turbopack loader in this project.
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },

  async rewrites() {
    // Browser code calls same-origin `/api/*`. Next.js forwards those requests
    // to the Rust backend, so the HttpOnly cookie is set on the frontend
    // origin and the browser never needs a cross-origin request.
    const backendApiUrl = (
      process.env.BACKEND_API_URL ?? "http://localhost:3001"
    ).replace(/\/$/, "");

    return [
      {
        source: "/api/:path*",
        destination: `${backendApiUrl}/:path*`,
      },
    ];
  },
};

export default nextConfig;
