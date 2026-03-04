import { describe, it, expect } from 'vitest';
import { generateId, getFileNameFromPath, isValidEnvKey, isValidKey } from '../utils/helpers';

describe('generateId', () => {
  it('should generate unique IDs', () => {
    const id1 = generateId();
    const id2 = generateId();
    expect(id1).not.toBe(id2);
  });

  it('should include field_ prefix', () => {
    const id = generateId();
    expect(id).toMatch(/^field_/);
  });

  it('should include timestamp', () => {
    const id = generateId();
    expect(id).toMatch(/^field_\d+_\d+$/);
  });
});

describe('getFileNameFromPath', () => {
  it('should extract filename from Unix path', () => {
    expect(getFileNameFromPath('/home/user/config.json')).toBe('config');
  });

  it('should extract filename from Windows path', () => {
    expect(getFileNameFromPath('C:\\Users\\name\\config.toml')).toBe('config');
  });

  it('should handle filename without extension', () => {
    expect(getFileNameFromPath('/home/user/Makefile')).toBe('Makefile');
  });

  it('should handle filename with multiple dots', () => {
    expect(getFileNameFromPath('/home/user/config.prod.json')).toBe('config.prod');
  });

  it('should handle just filename', () => {
    expect(getFileNameFromPath('config.yaml')).toBe('config');
  });

  it('should handle hidden files (dotfiles)', () => {
    expect(getFileNameFromPath('/home/user/.env')).toBe('.env');
  });

  it('should handle empty string', () => {
    expect(getFileNameFromPath('')).toBe('');
  });
});

describe('isValidEnvKey', () => {
  it('should accept valid UPPER_SNAKE_CASE keys', () => {
    expect(isValidEnvKey('DATABASE_URL')).toBe(true);
    expect(isValidEnvKey('API_KEY')).toBe(true);
    expect(isValidEnvKey('PORT')).toBe(true);
    expect(isValidEnvKey('NODE_ENV')).toBe(true);
  });

  it('should accept keys with numbers', () => {
    expect(isValidEnvKey('AWS_S3_BUCKET')).toBe(true);
    expect(isValidEnvKey('API_V2_URL')).toBe(true);
  });

  it('should reject lowercase keys', () => {
    expect(isValidEnvKey('database_url')).toBe(false);
    expect(isValidEnvKey('apiKey')).toBe(false);
  });

  it('should reject keys starting with number', () => {
    expect(isValidEnvKey('2FA_SECRET')).toBe(false);
    expect(isValidEnvKey('123_KEY')).toBe(false);
  });

  it('should reject keys with special characters', () => {
    expect(isValidEnvKey('API-KEY')).toBe(false);
    expect(isValidEnvKey('API.KEY')).toBe(false);
    expect(isValidEnvKey('API KEY')).toBe(false);
  });

  it('should reject empty string', () => {
    expect(isValidEnvKey('')).toBe(false);
  });
});

describe('isValidKey', () => {
  describe('ENV format', () => {
    it('should return warning for non-UPPER_SNAKE_CASE keys', () => {
      const result = isValidKey('databaseUrl', 'env');
      expect(result.valid).toBe(true);
      expect(result.warning).toContain('UPPER_SNAKE_CASE');
    });

    it('should not warn for valid ENV keys', () => {
      const result = isValidKey('DATABASE_URL', 'env');
      expect(result.valid).toBe(true);
      expect(result.warning).toBeUndefined();
    });
  });

  describe('JSON format', () => {
    it('should warn about keys with spaces', () => {
      const result = isValidKey('my key', 'json');
      expect(result.valid).toBe(true);
      expect(result.warning).toContain('spaces');
    });

    it('should accept keys without spaces', () => {
      const result = isValidKey('myKey', 'json');
      expect(result.valid).toBe(true);
      expect(result.warning).toBeUndefined();
    });

    it('should accept keys with special characters', () => {
      const result = isValidKey('my-key', 'json');
      expect(result.valid).toBe(true);
      expect(result.warning).toBeUndefined();
    });
  });

  describe('YAML format', () => {
    it('should warn about keys with spaces', () => {
      const result = isValidKey('my key', 'yaml');
      expect(result.valid).toBe(true);
      expect(result.warning).toContain('spaces');
    });

    it('should accept keys without spaces', () => {
      const result = isValidKey('myKey', 'yaml');
      expect(result.valid).toBe(true);
      expect(result.warning).toBeUndefined();
    });
  });

  describe('TOML format', () => {
    it('should warn about keys starting with numbers', () => {
      const result = isValidKey('123key', 'toml');
      expect(result.valid).toBe(true);
      expect(result.warning).toContain('letter or underscore');
    });

    it('should warn about keys with special characters', () => {
      const result = isValidKey('my.key', 'toml');
      expect(result.valid).toBe(true);
      expect(result.warning).toContain('letter or underscore');
    });

    it('should accept valid TOML keys', () => {
      const result = isValidKey('my_key', 'toml');
      expect(result.valid).toBe(true);
      expect(result.warning).toBeUndefined();
    });

    it('should accept keys starting with underscore', () => {
      const result = isValidKey('_private', 'toml');
      expect(result.valid).toBe(true);
      expect(result.warning).toBeUndefined();
    });

    it('should accept keys with hyphens', () => {
      const result = isValidKey('my-key', 'toml');
      expect(result.valid).toBe(true);
      expect(result.warning).toBeUndefined();
    });
  });

  describe('Empty keys', () => {
    it('should return invalid for empty string', () => {
      expect(isValidKey('', 'json').valid).toBe(false);
      expect(isValidKey('', 'yaml').valid).toBe(false);
      expect(isValidKey('', 'toml').valid).toBe(false);
      expect(isValidKey('', 'env').valid).toBe(false);
    });

    it('should return invalid for whitespace-only string', () => {
      expect(isValidKey('   ', 'json').valid).toBe(false);
      expect(isValidKey('\t', 'yaml').valid).toBe(false);
    });
  });
});
