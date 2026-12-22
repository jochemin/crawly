const BASE_URL = 'https://crawly.watch';

const request = async (path, { timeoutMs = 15000 } = {}) => {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    const response = await fetch(`${BASE_URL}${path}`, { signal: controller.signal });
    if (!response.ok) {
      const error = new Error(`Request failed with status ${response.status}`);
      error.status = response.status;
      try {
        error.body = await response.json();
      } catch (_) {
        error.body = null;
      }
      throw error;
    }
    return await response.json();
  } catch (error) {
    if (error.name === 'AbortError') {
      const timeoutError = new Error('Request timed out');
      timeoutError.timeout = true;
      throw timeoutError;
    }
    throw error;
  } finally {
    clearTimeout(timer);
  }
};

export const fetchStats = async () => {
  try {
    return await request('/api/stats');
  } catch (error) {
    console.error('Error fetching stats:', error);
    throw error;
  }
};

export const fetchRecentNodes = async (limit = 20, before = null) => {
  try {
    let path = `/api/nodes?limit=${limit}`;
    if (before) {
      path += `&before=${encodeURIComponent(before)}`;
    }
    return await request(path);
  } catch (error) {
    console.error('Error fetching recent nodes:', error);
    throw error;
  }
};

export const fetchNodeDetails = async (address) => {
  try {
    return await request(`/api/node/${encodeURIComponent(address)}`);
  } catch (error) {
    console.error('Error fetching node details:', error);
    throw error;
  }
};

export const fetchSoftwareStats = async () => {
  try {
    return await request('/api/software_stats');
  } catch (error) {
    console.error('Error fetching software stats:', error);
    throw error;
  }
};

export const fetchIncomingStats = async () => {
  try {
    return await request('/api/incoming_stats');
  } catch (error) {
    console.error('Error fetching incoming stats:', error);
    throw error;
  }
};

export const fetchNetworkHealth = async () => {
  try {
    return await request('/api/stats/health');
  } catch (error) {
    console.error('Error fetching network health:', error);
    throw error;
  }
};

export const fetchHistoricalStats = async (range = '24h') => {
  try {
    return await request(`/api/stats/history?range=${range}`);
  } catch (error) {
    console.error('Error fetching historical stats:', error);
    throw error;
  }
};

export const fetchSoftwareHistory = async (range = '24h') => {
  try {
    return await request(`/api/software_history?range=${range}`);
  } catch (error) {
    console.error('Error fetching software history:', error);
    throw error;
  }
};

export const fetchCountries = async () => {
  try {
    return await request('/api/stats/countries');
  } catch (error) {
    console.error('Error fetching countries:', error);
    throw error;
  }
};

export const fetchProviders = async () => {
  try {
    return await request('/api/stats/providers');
  } catch (error) {
    console.error('Error fetching providers:', error);
    throw error;
  }
};

export const searchNodes = async (query) => {
  try {
    return await request(`/api/nodes/search?q=${encodeURIComponent(query)}`);
  } catch (error) {
    console.error('Error searching nodes:', error);
    throw error;
  }
};

export const fetchSummary = async () => {
  try {
    return await request('/api/v2/summary');
  } catch (error) {
    console.error('Error fetching summary:', error);
    throw error;
  }
};

export const fetchSoftwareV2 = async () => {
  try {
    return await request('/api/v2/software');
  } catch (error) {
    console.error('Error fetching software stats:', error);
    throw error;
  }
};

export const fetchDecentralization = async () => {
  try {
    return await request('/api/v2/decentralization');
  } catch (error) {
    console.error('Error fetching decentralization:', error);
    throw error;
  }
};

export const fetchNonListening = async () => {
  try {
    return await request('/api/v2/nonlistening');
  } catch (error) {
    console.error('Error fetching non-listening estimate:', error);
    throw error;
  }
};

export const fetchClusters = async () => {
  try {
    return await request('/api/v2/clusters');
  } catch (error) {
    console.error('Error fetching clusters:', error);
    throw error;
  }
};

export const fetchFeatures = async () => {
  try {
    return await request('/api/v2/features');
  } catch (error) {
    console.error('Error fetching features:', error);
    throw error;
  }
};

export const fetchHistoryV2 = async (metric, range, share = false) => {
  try {
    let path = `/api/v2/history?metric=${encodeURIComponent(metric)}&range=${range}`;
    if (share) {
      path += '&share=true';
    }
    return await request(path);
  } catch (error) {
    console.error('Error fetching history:', error);
    throw error;
  }
};

export const fetchNodeV2 = async (address) => {
  try {
    return await request(`/api/v2/node/${encodeURIComponent(address)}`);
  } catch (error) {
    console.error('Error fetching node details:', error);
    throw error;
  }
};

export const checkNode = async (address, port) => {
  try {
    return await request(
      `/api/v2/check?address=${encodeURIComponent(address)}&port=${encodeURIComponent(port)}`,
      { timeoutMs: 40000 }
    );
  } catch (error) {
    console.error('Error checking node:', error);
    throw error;
  }
};

export const fetchBlocks = async (limit = 20) => {
  try {
    return await request(`/api/v2/blocks?limit=${limit}`);
  } catch (error) {
    console.error('Error fetching blocks:', error);
    throw error;
  }
};

export const fetchPropagation = async (days = 7) => {
  try {
    return await request(`/api/v2/propagation?days=${days}`);
  } catch (error) {
    console.error('Error fetching propagation:', error);
    throw error;
  }
};

// Same server for the background alerts (modules/crawly-alerts).
export const API_BASE_URL = BASE_URL;
