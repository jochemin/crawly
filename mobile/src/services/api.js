import Constants from 'expo-constants';

// Get API URL from app.json extra config, fallback to production
const getBaseUrl = () => {
  // Try to get from EAS build profile or app.json extra
  const extra = Constants.expoConfig?.extra || {};
  
  // In production builds, use the production server
  // In development, use the local IP
  if (__DEV__) {
    return extra.apiUrlDev || 'http://192.168.0.219:3000';
  }
  
  return extra.apiUrlProd || 'http://170.75.173.236:3000';
};

const BASE_URL = getBaseUrl();

export const fetchStats = async () => {
  try {
    const response = await fetch(`${BASE_URL}/api/stats`);
    if (!response.ok) throw new Error('Network response was not ok');
    return await response.json();
  } catch (error) {
    console.error('Error fetching stats:', error);
    throw error;
  }
};

export const fetchRecentNodes = async (limit = 20, page = 1) => {
  try {
    const response = await fetch(`${BASE_URL}/api/nodes?limit=${limit}&page=${page}`);
    if (!response.ok) throw new Error('Network response was not ok');
    return await response.json();
  } catch (error) {
    console.error('Error fetching recent nodes:', error);
    throw error;
  }
};

export const fetchNodeDetails = async (address) => {
  try {
    const response = await fetch(`${BASE_URL}/api/node/${address}`);
    if (!response.ok) throw new Error('Network response was not ok');
    return await response.json();
  } catch (error) {
    console.error('Error fetching node details:', error);
    throw error;
  }
};

export const fetchSoftwareStats = async () => {
  try {
    const response = await fetch(`${BASE_URL}/api/software_stats`);
    if (!response.ok) throw new Error('Network response was not ok');
    return await response.json();
  } catch (error) {
    console.error('Error fetching software stats:', error);
    throw error;
  }
};

export const fetchIncomingStats = async () => {
  try {
    const response = await fetch(`${BASE_URL}/api/incoming_stats`);
    if (!response.ok) throw new Error('Network response was not ok');
    return await response.json();
  } catch (error) {
    console.error('Error fetching incoming stats:', error);
    throw error;
  }
};

export const fetchHistoricalStats = async (range = '24h') => {
  try {
    const response = await fetch(`${BASE_URL}/api/stats/history?range=${range}`);
    if (!response.ok) throw new Error('Network response was not ok');
    return await response.json();
  } catch (error) {
    console.error('Error fetching historical stats:', error);
    throw error;
  }
};

export const searchNodes = async (query) => {
  try {
    const response = await fetch(`${BASE_URL}/api/nodes/search?q=${encodeURIComponent(query)}`);
    if (!response.ok) throw new Error('Network response was not ok');
    return await response.json();
  } catch (error) {
    console.error('Error searching nodes:', error);
    throw error;
  }
};
