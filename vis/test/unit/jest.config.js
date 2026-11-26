/**
 * Jest configuration for unit tests
 */

export default {
    preset: 'ts-jest',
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
};
