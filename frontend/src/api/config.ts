import type { ConfigField } from '../types';

const API_BASE = '/api';

interface ParseResponse {
  success: boolean;
  fields: ConfigField[] | null;
  error: string | null;
  detectedFormat: string | null;
}

interface SerializeResponse {
  success: boolean;
  content: string | null;
  error: string | null;
}

interface DetectResponse {
  success: boolean;
  format: string | null;
}

export const api = {
  async parse(content: string, format: string): Promise<ParseResponse> {
    const response = await fetch(`${API_BASE}/parse`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ content, format }),
    });
    return response.json();
  },

  async serialize(fields: ConfigField[], format: string): Promise<SerializeResponse> {
    const response = await fetch(`${API_BASE}/serialize`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ fields, format }),
    });
    return response.json();
  },

  async detect(content: string): Promise<DetectResponse> {
    const response = await fetch(`${API_BASE}/detect`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ content }),
    });
    return response.json();
  },

  async convert(
    fields: ConfigField[],
    fromFormat: string,
    toFormat: string
  ): Promise<SerializeResponse> {
    const response = await fetch(`${API_BASE}/convert`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ fields, fromFormat, toFormat }),
    });
    return response.json();
  },
};
