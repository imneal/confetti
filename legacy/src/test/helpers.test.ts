import { describe, it, expect } from 'vitest';
import {
  generateId,
  getFileNameFromPath,
  getExtensionFromPath,
  isValidEnvKey,
  isValidKey,
  parseValue,
} from '../utils/helpers';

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
});

describe('getExtensionFromPath', () => {
  it('should extract extension from path', () => {
    expect(getExtensionFromPath('/home/user/config.json')).toBe('json');
  });

  it('should return lowercase extension', () => {
    expect(getExtensionFromPath('/home/user/config.JSON')).toBe('json');
  });

  it('should return empty string for no extension', () => {
    expect(getExtensionFromPath('/home/user/Makefile')).toBe('');
  });

  it('should handle multiple dots', () => {
    expect(getExtensionFromPath('/home/user/config.prod.json')).toBe('json');
  });
});

describe('isValidEnvKey', () => {
  it('should accept valid UPPER_SNAKE_CASE keys', () => {
    expect(isValidEnvKey('DATABASE_URL')).toBe(true);
    expect(isValidEnvKey('API_KEY')).toBe(true);
    expect(isValidEnvKey('PORT')).toBe(true);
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
  });

  describe('TOML format', () => {
    it('should warn about keys starting with numbers', () => {
      const result = isValidKey('123key', 'toml');
      expect(result.valid).toBe(true);
      expect(result.warning).toContain('letter or underscore');
    });

    it('should accept valid TOML keys', () => {
      const result = isValidKey('my_key', 'toml');
      expect(result.valid).toBe(true);
      expect(result.warning).toBeUndefined();
    });
  });

  describe('Empty keys', () => {
    it('should return invalid for empty string', () => {
      expect(isValidKey('', 'json').valid).toBe(false);
      expect(isValidKey('   ', 'yaml').valid).toBe(false);
    });
  });
});

describe('parseValue', () => {
  it('should parse number values', () => {
    expect(parseValue('42', 'number')).toBe(42);
    expect(parseValue('3.14', 'number')).toBe(3.14);
    expect(parseValue('-10', 'number')).toBe(-10);
  });

  it('should return 0 for invalid numbers', () => {
    expect(parseValue('abc', 'number')).toBe(0);
    expect(parseValue('', 'number')).toBe(0);
  });

  it('should parse boolean values', () => {
    expect(parseValue('true', 'boolean')).toBe(true);
    expect(parseValue('TRUE', 'boolean')).toBe(true);
    expect(parseValue('false', 'boolean')).toBe(false);
    expect(parseValue('FALSE', 'boolean')).toBe(false);
  });

  it('should return false for non-true boolean strings', () => {
    expect(parseValue('yes', 'boolean')).toBe(false);
    expect(parseValue('1', 'boolean')).toBe(false);
  });

  it('should return string as-is for string type', () => {
    expect(parseValue('hello', 'string')).toBe('hello');
    expect(parseValue('123', 'string')).toBe('123');
  });
});
