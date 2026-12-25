#!/usr/bin/env node
import {
  MIN_SUPPORTED_NODE_DESCRIPTION,
  isNodeVersionSupported,
  versions_default
} from "../_node-chunks/chunk-3UTG25BD.js";
import "../_node-chunks/chunk-S2NL53U6.js";
import {
  resolvePackageDir
} from "../_node-chunks/chunk-HF25KIGM.js";
import "../_node-chunks/chunk-E5IASWPT.js";
import {
  require_dist
} from "../_node-chunks/chunk-J2CUKLCU.js";
import {
  join
} from "../_node-chunks/chunk-JJKSTTMX.js";
import {
  __toESM
} from "../_node-chunks/chunk-PQZIOGBY.js";

// src/bin/dispatcher.ts
import Module from "node:module";
import { pathToFileURL } from "node:url";
import { logger } from "storybook/internal/node-logger";
var import_ts_dedent = __toESM(require_dist(), 1);
isNodeVersionSupported(process.versions.node) || (logger.error(
  import_ts_dedent.dedent`To run Storybook, you need Node.js version ${MIN_SUPPORTED_NODE_DESCRIPTION}.
    You are currently running Node.js ${process.version}. Please upgrade your Node.js installation.`
), process.exit(1));
async function run() {
  Module.enableCompileCache();
  let args = process.argv.slice(2);
  if (args[0] === "ai" && (logger.error(
    import_ts_dedent.dedent`The \`storybook ai\` command was removed in Storybook 11.
      Run \`npx storybook skills setup\` instead of \`storybook ai setup\`, and \`npx storybook tools\` for the other \`ai\` subcommands.`
  ), process.exit(1)), args[0] === "tools" && !args.includes("--no-attach") && (process.env.STORYBOOK_ATTACHED_TOOLS = "true"), ["dev", "build", "index", "tools", "skills"].includes(args[0])) {
    await import(pathToFileURL(join(resolvePackageDir("storybook"), "dist/bin/core.js")).href);
    return;
  }
  let {
    JsPackageManagerFactory,
    executeNodeCommand,
    getPkgPrNewPackageSpecifier,
    getRemotePackageRunnerArgs,
    resolveStorybookVersionSpecifier,
    runStorybookInstallPrecheck,
    STORYBOOK_VERSION_SPECIFIER_ENV
  } = await import("storybook/internal/common"), targetCli = args[0] === "init" ? {
    pkg: "create-storybook",
    args: args.slice(1)
  } : {
    pkg: "@storybook/cli",
    args
  }, storybookVersionSpecifier = resolveStorybookVersionSpecifier();
  storybookVersionSpecifier && (process.env[STORYBOOK_VERSION_SPECIFIER_ENV] = storybookVersionSpecifier);
  let dispatchedVersion = getPkgPrNewPackageSpecifier(targetCli.pkg, storybookVersionSpecifier) ?? versions_default[targetCli.pkg];
  try {
    let { default: targetCliPackageJson } = await import(`${targetCli.pkg}/package.json`, {
      with: { type: "json" }
    });
    if (targetCliPackageJson.version === versions_default[targetCli.pkg]) {
      executeNodeCommand({
        scriptPath: join(resolvePackageDir(targetCli.pkg), "dist/bin/index.js"),
        args: targetCli.args,
        options: {
          stdio: "inherit"
        }
      }).on("exit", (code) => {
        process.exit(code ?? 1);
      });
      return;
    }
  } catch {
  }
  let packageManager = JsPackageManagerFactory.getPackageManager(), hasFlag = (long, short) => args.some(
    (arg) => arg === long || /^-[^-]/.test(arg) && arg.slice(1).split("c")[0].includes(short)
  ), installsNothing = hasFlag("--help", "h") || args[0] === "upgrade" && hasFlag("--dry-run", "n");
  if ((args[0] === "upgrade" || args[0] === "init") && !installsNothing) {
    let { detectAgent } = await import("../_node-chunks/detect-agent-ZGT4WPMD.js"), agentFlag = args.findLast((arg) => arg === "--agent" || arg === "--no-agent"), isAgentInit = args[0] === "init" && (agentFlag ? agentFlag === "--agent" : !!detectAgent());
    try {
      await runStorybookInstallPrecheck(packageManager, {
        storybookVersion: versions_default.storybook,
        installContext: args[0] === "init" ? "create" : "upgrade",
        yes: hasFlag("--yes", "y") || isAgentInit
      });
    } catch {
      process.exit(1);
    }
  }
  packageManager.runPackageCommand({
    args: getRemotePackageRunnerArgs(
      packageManager.type,
      targetCli.pkg,
      dispatchedVersion,
      targetCli.args
    ),
    useRemotePkg: !0,
    stdio: "inherit"
  }).on("exit", (code) => {
    process.exit(code ?? 1);
  });
}
run();
