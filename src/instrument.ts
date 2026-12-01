import * as Sentry from '@sentry/react';

const dsn = import.meta.env.VITE_SENTRY_DSN;

Sentry.init({
  dsn,
  enabled: Boolean(dsn),
  environment: import.meta.env.DEV ? 'development' : 'production',
  release: import.meta.env.VITE_SENTRY_RELEASE,
  dataCollection: { userInfo: false },
  tracesSampleRate: import.meta.env.DEV ? 1.0 : 0.1,
  tracePropagationTargets: [
    /^http:\/\/(localhost|127\.0\.0\.1)(:\d+)?/,
    /^https:\/\/halabi-online-api\.vercel\.app/,
  ],
  integrations: [
    Sentry.browserTracingIntegration(),
    Sentry.replayIntegration({ maskAllText: true, blockAllMedia: true }),
    Sentry.consoleLoggingIntegration({ levels: ['warn', 'error'] }),
  ],
  replaysSessionSampleRate: import.meta.env.DEV ? 1.0 : 0.1,
  replaysOnErrorSampleRate: 1.0,
});
