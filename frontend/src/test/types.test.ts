import { describe, it, expect } from 'vitest';
import {
  FORMAT_SUPPORTED_TYPES,
  FORMAT_EXTENSIONS,
  FORMAT_LABELS,
  type ConfigFormat,
  type ValueType,
} from '../types';

describe('FORMAT_SUPPORTED_TYPES', () => {
  it('should define supported types for env format', () => {
    expect(FORMAT_SUPPORTED_TYPES.env).toEqual(['string']);
  });

  it('should define all types for json format', () => {
    expect(FORMAT_SUPPORTED_TYPES.json).toContain('string');
    expect(FORMAT_SUPPORTED_TYPES.json).toContain('number');
    expect(FORMAT_SUPPORTED_TYPES.json).toContain('boolean');
    expect(FORMAT_SUPPORTED_TYPES.json).toContain('array');
    expect(FORMAT_SUPPORTED_TYPES.json).toContain('object');
  });

  it('should define all types for yaml format', () => {
    expect(FORMAT_SUPPORTED_TYPES.yaml).toContain('string');
    expect(FORMAT_SUPPORTED_TYPES.yaml).toContain('number');
    expect(FORMAT_SUPPORTED_TYPES.yaml).toContain('boolean');
    expect(FORMAT_SUPPORTED_TYPES.yaml).toContain('array');
    expect(FORMAT_SUPPORTED_TYPES.yaml).toContain('object');
  });

  it('should define all types for toml format', () => {
    expect(FORMAT_SUPPORTED_TYPES.toml).toContain('string');
    expect(FORMAT_SUPPORTED_TYPES.toml).toContain('number');
    expect(FORMAT_SUPPORTED_TYPES.toml).toContain('boolean');
    expect(FORMAT_SUPPORTED_TYPES.toml).toContain('array');
    expect(FORMAT_SUPPORTED_TYPES.toml).toContain('object');
  });

  it('should have entries for all formats', () => {
    const formats: ConfigFormat[] = ['env', 'json', 'yaml', 'toml'];
    formats.forEach((format) => {
      expect(FORMAT_SUPPORTED_TYPES[format]).toBeDefined();
      expect(Array.isArray(FORMAT_SUPPORTED_TYPES[format])).toBe(true);
    });
  });
});

describe('FORMAT_EXTENSIONS', () => {
  it('should map env to .env', () => {
    expect(FORMAT_EXTENSIONS.env).toBe('.env');
  });

  it('should map json to .json', () => {
    expect(FORMAT_EXTENSIONS.json).toBe('.json');
  });

  it('should map yaml to .yaml', () => {
    expect(FORMAT_EXTENSIONS.yaml).toBe('.yaml');
  });

  it('should map toml to .toml', () => {
    expect(FORMAT_EXTENSIONS.toml).toBe('.toml');
  });

  it('should have entries for all formats', () => {
    const formats: ConfigFormat[] = ['env', 'json', 'yaml', 'toml'];
    formats.forEach((format) => {
      expect(FORMAT_EXTENSIONS[format]).toBeDefined();
      expect(FORMAT_EXTENSIONS[format].startsWith('.')).toBe(true);
    });
  });
});

describe('FORMAT_LABELS', () => {
  it('should have human-readable labels', () => {
    expect(FORMAT_LABELS.env).toBe('Environment (.env)');
    expect(FORMAT_LABELS.json).toBe('JSON');
    expect(FORMAT_LABELS.yaml).toBe('YAML');
    expect(FORMAT_LABELS.toml).toBe('TOML');
  });

  it('should have entries for all formats', () => {
    const formats: ConfigFormat[] = ['env', 'json', 'yaml', 'toml'];
    formats.forEach((format) => {
      expect(FORMAT_LABELS[format]).toBeDefined();
      expect(typeof FORMAT_LABELS[format]).toBe('string');
    });
  });
});

describe('Type definitions', () => {
  it('should allow all valid ConfigFormat values', () => {
    const formats: ConfigFormat[] = ['env', 'json', 'yaml', 'toml'];
    expect(formats.length).toBe(4);
  });

  it('should allow all valid ValueType values', () => {
    const types: ValueType[] = ['string', 'number', 'boolean', 'array', 'object'];
    expect(types.length).toBe(5);
  });
});
