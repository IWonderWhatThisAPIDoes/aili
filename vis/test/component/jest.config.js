/**
 * Jest configuration for tests that must be run with Puppeteer
 */

import merge from 'merge';
import tsPreset from 'ts-jest/jest-preset.js';
import puppeteer from 'jest-puppeteer/jest-preset.js';

export default merge.recursive(
    {
        testMatch: ['<rootDir>/**/*.test.[jt]s'],
        moduleNameMapper: {
            // Ignore CSS file imports
            '\\.css$': 'identity-obj-proxy',
        },
        transform: {
            '\\.tsx?$': [
                'ts-jest',
                {
                    tsconfig: {
                        target: 'es2024',
                        moduleResolution: 'bundler',
                        noUncheckedSideEffectImports: false,
                        skipLibCheck: true,
                    },
                },
            ],
        },
    },
    tsPreset,
    puppeteer,
);
