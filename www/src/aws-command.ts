import { AWS_CLI_VERSION, initialize, topLevelHelp } from "aws-cli-wasm";
import { ComponentExit, createWasiCli } from "./wasi-cli";
import { preopens, types } from "./wasi-filesystem";

export const main = async (
  args: string[],
  envVars: Record<string, string> | undefined,
  stdIn: string | null,
  stdOut: (message: string) => void,
  stdErr: (message: string) => void,
  preOpened: Record<string, string>,
  providers: Parameters<typeof initialize>[1],
) => {
  // args[0] is the "aws" program name (see web-shell.ts); args[1] is the
  // service token (e.g. "s3") used to pick which component to fetch.
  const service = args[1];

  // No single component holds the top-level --help/--version listing
  // anymore (each service is its own component), so handle those cases
  // here instead of trying to load a component for them.
  if (service === undefined || service === "--help" || service === "-h" || service === "help") {
    stdOut(`${topLevelHelp()}\n`);
    return;
  }
  if (service === "--version" || service === "-V") {
    stdOut(`${AWS_CLI_VERSION}\n`);
    return;
  }

  // Preopens are configured once at shell startup (see web-shell.ts) so the
  // OPFS-backed adapter keeps a single in-memory tree across commands.
  const filesystem = { preopens, types };

  // Create custom WASI CLI
  const { cli, exitPromise } = await createWasiCli(stdIn, stdOut, stdErr, preOpened);

  // Create WASIShim with custom CLI, filesystem, and sandbox config
  const command = await initialize(service, providers, {
    cli,
    filesystem,
    sandbox: {
      env: envVars,
      args,
      enableNetwork: true,
    },
  });

  // Run the command. If the guest calls `exit()`, the generated bindings
  // never settle `run.run()`'s promise, so race against `exitPromise` too.
  try {
    await Promise.race([command.run.run(), exitPromise]);
  } catch (err) {
    if (!(err instanceof ComponentExit)) {
      throw err;
    }
  }
};
