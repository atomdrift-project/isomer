#!/usr/bin/env node
import {
  Client,
  NodeOAuthClientProvider,
  connectToRemoteServer,
  createFetchWithInit,
  createLazyAuthCoordinator,
  debugLog,
  discoverOAuthServerInfo,
  fetchWithMcpHeaders,
  hasUsableTokens,
  headersWithHeaderCommand,
  log,
  parseCommandLineArgs,
  serverIssuesAuthChallenge,
  setupSignalHandlers,
  version
} from "./chunk-P3SMAMZU.js";
import "./chunk-MLKGABMK.js";

// src/client.ts
import { EventEmitter } from "events";

// src/lib/client-diagnostics.ts
function attachClientDiagnostics(client, transport, onClose) {
  const dispatch = transport.onmessage;
  transport.onmessage = (message, extra) => {
    log("Received message:", JSON.stringify(message, null, 2));
    dispatch?.(message, extra);
  };
  client.onerror = (error) => {
    log("Transport error:", error);
  };
  client.onclose = () => {
    log("Connection closed.");
    onClose();
  };
}

// src/client.ts
async function runClient(serverUrl, callbackPath, callbackPort, specifiedPort, headers, transportStrategy = "http-first", host, staticOAuthClientMetadata, staticOAuthClientInfo, clientMetadataUrl, useIdToken, useDeviceCode, useClientCredentials, tokenEndpoint, authorizeResource, skipResourceParameter, skipIssuerMetadataValidation, authorizationServer, authorizeParams, authTimeoutMs, serverUrlHash, authSuccessUrl, bindHost, noOAuth = false) {
  if (noOAuth) {
    return runClientWithoutOAuth(serverUrl, headers, transportStrategy);
  }
  const events = new EventEmitter();
  const strictPort = !!specifiedPort || !!staticOAuthClientInfo || !!clientMetadataUrl;
  const authCoordinator = createLazyAuthCoordinator(
    serverUrlHash,
    callbackPath,
    callbackPort,
    events,
    authTimeoutMs,
    strictPort,
    authSuccessUrl,
    bindHost
  );
  log("Discovering OAuth server configuration...");
  const discoveryResult = await discoverOAuthServerInfo(serverUrl, headers, tokenEndpoint, authorizationServer);
  if (discoveryResult.protectedResourceMetadata) {
    log(`Discovered authorization server: ${discoveryResult.authorizationServerUrl}`);
    if (discoveryResult.protectedResourceMetadata.scopes_supported) {
      debugLog("Protected Resource Metadata scopes", {
        scopes_supported: discoveryResult.protectedResourceMetadata.scopes_supported
      });
    }
  } else {
    debugLog("No Protected Resource Metadata found, using server URL as authorization server");
  }
  const authProvider = new NodeOAuthClientProvider({
    serverUrl: discoveryResult.authorizationServerUrl,
    resourceServerUrl: serverUrl,
    callbackPath,
    callbackPort,
    host,
    clientName: "MCP CLI Client",
    staticOAuthClientMetadata,
    staticOAuthClientInfo,
    clientMetadataUrl,
    useIdToken,
    useDeviceCode,
    useClientCredentials,
    tokenEndpoint,
    fetchFn: createFetchWithInit(fetchWithMcpHeaders, { headers }),
    authorizeResource,
    skipResourceParameter,
    skipIssuerMetadataValidation,
    authorizationServer,
    authorizeParams,
    serverUrlHash,
    authorizationServerMetadata: discoveryResult.authorizationServerMetadata,
    protectedResourceMetadata: discoveryResult.protectedResourceMetadata,
    wwwAuthenticateScope: discoveryResult.wwwAuthenticateScope,
    // The browser follows the redirect as soon as it is handed the URL, and the code it carries is
    // dropped on the floor if nothing is listening yet. The SDK opens that URL from inside its own
    // 401 handler, before the refusal reaches the caller, so the callback server has to be started
    // from here. `authInitializer` is declared below; this only runs once a sign-in has begun.
    ensureCallbackServer: async () => ({ skipBrowserAuth: (await authInitializer()).skipBrowserAuth })
  });
  const client = new Client(
    {
      name: "mcp-remote",
      version
    },
    {
      capabilities: {}
    }
  );
  let server = null;
  const authInitializer = async (options) => {
    const authState = await authCoordinator.initializeAuth(options);
    server = authState.server;
    if (authState.actualPort !== callbackPort) {
      log(`Using callback port ${authState.actualPort}`);
      authProvider.setCallbackPort(authState.actualPort);
    }
    return {
      waitForAuthCode: authState.waitForAuthCode,
      skipBrowserAuth: authState.skipBrowserAuth
    };
  };
  if (!useDeviceCode && !await hasUsableTokens(serverUrlHash) && await serverIssuesAuthChallenge(serverUrl, headersWithHeaderCommand(headers))) {
    await authInitializer();
  }
  try {
    const transport = await connectToRemoteServer(client, serverUrl, authProvider, headers, authInitializer, transportStrategy);
    await listAndExit(client, transport, () => server?.close());
  } catch (error) {
    log("Fatal error:", error);
    if (server) {
      server.close();
    }
    process.exit(1);
  }
}
async function listAndExit(client, transport, closeCallbackServer) {
  attachClientDiagnostics(client, transport, () => process.exit(0));
  setupSignalHandlers(async () => {
    log("\nClosing connection...");
    await client.close();
    closeCallbackServer();
  });
  log("Connected successfully!");
  try {
    log("Requesting tools list...");
    const tools = await client.request({ method: "tools/list" });
    log("Tools:", JSON.stringify(tools, null, 2));
  } catch (e) {
    log("Error requesting tools list:", e);
  }
  try {
    log("Requesting resource list...");
    const resources = await client.request({ method: "resources/list" });
    log("Resources:", JSON.stringify(resources, null, 2));
  } catch (e) {
    log("Error requesting resources list:", e);
  }
  log("Exiting OK...");
  closeCallbackServer();
  process.exit(0);
}
async function runClientWithoutOAuth(serverUrl, headers, transportStrategy) {
  const client = new Client({ name: "mcp-remote", version }, { capabilities: {} });
  const refuseSignIn = async () => {
    throw new Error("A sign-in was requested, but --no-oauth is set");
  };
  try {
    const transport = await connectToRemoteServer(client, serverUrl, void 0, headers, refuseSignIn, transportStrategy);
    await listAndExit(client, transport, () => {
    });
  } catch (error) {
    log("Fatal error:", error);
    process.exit(1);
  }
}
parseCommandLineArgs(process.argv.slice(2), "Usage: mcp-remote-client <https://server-url> [callback-port] [--debug]").then(
  ({
    serverUrl,
    callbackPath,
    callbackPort,
    specifiedPort,
    headers,
    transportStrategy,
    host,
    staticOAuthClientMetadata,
    staticOAuthClientInfo,
    clientMetadataUrl,
    useIdToken,
    useDeviceCode,
    useClientCredentials,
    tokenEndpoint,
    authorizeResource,
    skipResourceParameter,
    skipIssuerMetadataValidation,
    authorizationServer,
    authorizeParams,
    authTimeoutMs,
    serverUrlHash,
    authSuccessUrl,
    bindHost,
    noOAuth
  }) => {
    return runClient(
      serverUrl,
      callbackPath,
      callbackPort,
      specifiedPort,
      headers,
      transportStrategy,
      host,
      staticOAuthClientMetadata,
      staticOAuthClientInfo,
      clientMetadataUrl,
      useIdToken,
      useDeviceCode,
      useClientCredentials,
      tokenEndpoint,
      authorizeResource,
      skipResourceParameter,
      skipIssuerMetadataValidation,
      authorizationServer,
      authorizeParams,
      authTimeoutMs,
      serverUrlHash,
      authSuccessUrl,
      bindHost,
      noOAuth
    );
  }
).catch((error) => {
  console.error("Fatal error:", error);
  process.exit(1);
});
