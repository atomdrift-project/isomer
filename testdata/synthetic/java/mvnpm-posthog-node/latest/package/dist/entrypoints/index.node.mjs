import { createModulerModifier } from "../extensions/error-tracking/modifiers/module.node.mjs";
import { addSourceContext } from "../extensions/error-tracking/modifiers/context-lines.node.mjs";
import { createBunDebugIdModifier } from "../extensions/error-tracking/modifiers/bun-debug-ids.node.mjs";
import { createRelativePathModifier } from "../extensions/error-tracking/modifiers/relative-path.node.mjs";
import { instrumentBunServe, noteAppCapture } from "../extensions/bun-serve.mjs";
import { PostHogBackendClient } from "../client.mjs";
import { ErrorTracking } from "@posthog/core";
import { PostHogContext } from "../extensions/context/context.mjs";
import { AsyncLocalStorageSpanContextManager } from "../extensions/context/span-context.node.mjs";
import { zlibCompressor } from "../compression.node.mjs";
import { gzipCompress } from "../gzip.node.mjs";
import { hostOsResourceAttributes } from "../host-os.node.mjs";
import { holdForExitFlush, registerExitFlush, unregisterExitFlush } from "../flush-on-exit.node.mjs";
export * from "../exports.mjs";
class PostHog extends PostHogBackendClient {
    registerExitFlush() {
        try {
            registerExitFlush(this, (deadlineMs)=>void this.flushBeforeExit(deadlineMs));
        } catch (error) {
            this._logger.error('Failed to register the flush on exit:', error);
        }
    }
    holdForExitFlush(holding) {
        try {
            holdForExitFlush(this, holding);
        } catch (error) {
            this._logger.error('Failed to keep the client for the flush on exit:', error);
        }
    }
    async _shutdown(shutdownTimeoutMs) {
        try {
            unregisterExitFlush(this);
        } catch  {}
        return super._shutdown(shutdownTimeoutMs);
    }
    getLibraryId() {
        return 'posthog-node';
    }
    compressPayload(payload) {
        return gzipCompress(payload, this.isDebug);
    }
    captureCompressor() {
        return zlibCompressor;
    }
    initializeContext() {
        return new PostHogContext();
    }
    initializeSpanContextManager() {
        return new AsyncLocalStorageSpanContextManager();
    }
    hostResourceAttributes() {
        return hostOsResourceAttributes();
    }
    _startRuntimeExceptionCapture() {
        return instrumentBunServe(this);
    }
    _noteExplicitCapture(error) {
        noteAppCapture(this, error);
    }
    createErrorPropertiesBuilder() {
        return new ErrorTracking.ErrorPropertiesBuilder([
            new ErrorTracking.EventCoercer(),
            new ErrorTracking.ErrorCoercer(),
            new ErrorTracking.ObjectCoercer(),
            new ErrorTracking.StringCoercer(),
            new ErrorTracking.PrimitiveCoercer()
        ], ErrorTracking.createStackParser("node:javascript", ErrorTracking.nodeStackLineParser), [
            createModulerModifier(),
            (frames)=>addSourceContext(frames, void 0, this._logger),
            ...process.versions?.bun ? [
                createBunDebugIdModifier()
            ] : [],
            createRelativePathModifier()
        ]);
    }
}
export { PostHog };
