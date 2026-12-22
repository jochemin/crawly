// English texts for the per-country pages /nodes/<country> (namespace "country").
export default {
  title: 'Bitcoin nodes in {country}: how many and where | Crawly',
  description: '{nodes} reachable Bitcoin nodes in {country}, {share} of the nodes Crawly could locate, as of {date}.',
  'jsonld.name': 'Bitcoin nodes in {country}',
  h1: 'Bitcoin nodes in {country}',
  lead: 'Crawly can reach {nodes} Bitcoin nodes in {country}, {share} of the nodes Crawly could locate, as of {date}. That ranks {country} {rank} of {total} countries.',
  last90: 'Last 90 days',
  sparkLabel: 'Reachable nodes in {country}, last 90 days',
  change: 'Change between the first and last valid point: {delta}.',
  note: 'Nodes on Tor and I2P have no location, so they are not counted per country. The shares above are over located nodes, not over all reachable nodes. See <a href="{methodology}">how Crawly measures</a>.',
  navLabel: 'Country pages',
  all: 'All countries and providers',
  more: 'More nodes: {country}',
  fewer: 'Fewer nodes: {country}',
};
