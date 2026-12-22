import { snapshot, slug } from '../lib/snapshot.js';

export function clientPaths() {
  const clients = (snapshot.software.clients ?? []).filter((c) => c.nodes >= 20);
  return clients.map((c) => ({ params: { client: slug(c.client) }, props: { client: c } }));
}