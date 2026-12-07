import { STSClient, GetSessionTokenCommand } from "@aws-sdk/client-sts";
import { WASIShim } from "@bytecodealliance/preview2-shim/instantiation";
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { instantiate, ImportObject, Root } from "../component/s3/aws.js";

type WASIShimConfig = NonNullable<ConstructorParameters<typeof WASIShim>[0]>;
type Instantiate = typeof instantiate;

const dirname = path.dirname(fileURLToPath(import.meta.url));

// Every AWS service is its own component, each transpiled into its own
// directory (see packages/wasi-engine/build.rs). s3api shares the s3
// component (one SDK client). Keep in sync with SERVICES in
// wasi-engine/src/main.rs and loadComponentModule in index-browser.ts.
const SERVICES = new Set([
  "apigatewayv2",
  "athena",
  "cloudfront",
  "cloudtrail",
  "cloudwatch",
  "cognito-idp",
  "configservice",
  "dynamodb",
  "ec2",
  "ecs",
  "efs",
  "eks",
  "elasticache",
  "elbv2",
  "events",
  "glacier",
  "iam",
  "kms",
  "lambda",
  "logs",
  "rds",
  "redshift",
  "route53",
  "s3",
  "secretsmanager",
  "sns",
  "sqs",
  "ssm",
  "sts",
]);

export const AWS_CLI_VERSION = "aws-cli-wasm 0.0.1";

// No single component holds this listing anymore (each service is its own
// component), so the top-level --help/--version/bare-`aws` cases are handled
// directly here instead of being delegated to a guest. Keep in sync with
// print_help in wasi-engine/src/main.rs and topLevelHelp in index-browser.ts.
export const topLevelHelp = (): string =>
  `A WebAssembly-compiled AWS CLI.\n\n` +
  `Usage: aws [OPTIONS] <SERVICE> <SUBCOMMAND>...\n\n` +
  `Services:\n  ${[...SERVICES].join(", ")}, s3api\n\n` +
  "Run `aws <service> --help` for that service's subcommands.\n\n" +
  "Options:\n  -V, --version  Print version\n  -h, --help     Print help";

const resolveComponentDir = (service: string | undefined): string => {
  if (service === "s3api") {
    return "s3";
  }
  if (service && SERVICES.has(service)) {
    return service;
  }
  throw new Error(
    `Unknown or missing AWS service: ${service}; expected one of: ${[...SERVICES].join(", ")}`
  );
};

// Node's ESM loader resolves dynamic import() at runtime, unlike a browser
// bundler, so a computed path here is fine (no static-analysis constraint).
const loadComponentModule = (dir: string): Promise<{ instantiate: Instantiate }> =>
  import(`../component/${dir}/aws.js`);

const compileCoreFor = (dir: string): Parameters<Instantiate>[0] => {
  return async (url) => {
    const fullPath = path.resolve(dirname, "../component", dir, url);
    const bytes = await fs.readFile(fullPath);
    return WebAssembly.compile(bytes);
  };
};

interface AWSCredentials {
  accessKeyId: string;
  secretAccessKey: string;
  sessionToken?: string;
}

const credentialsFromEnv =
  () =>
  async (): Promise<AWSCredentials> => {
    const accessKeyId = process.env["AWS_ACCESS_KEY_ID"];
    const secretAccessKey = process.env["AWS_SECRET_ACCESS_KEY"];
    const sessionToken = process.env["AWS_SESSION_TOKEN"];
    if (!accessKeyId || !secretAccessKey) {
      throw new Error("Credentials not available");
    }
    const credentials: AWSCredentials = {
      accessKeyId,
      secretAccessKey,
      ...(sessionToken && { sessionToken }),
    };
    return credentials;
  };

const defaultCredentialsProvider = credentialsFromEnv();

const client = new STSClient({
  credentials: defaultCredentialsProvider,
  region: "us-east-1",
  useGlobalEndpoint: true,
});

const provideRegion = async (region: string | undefined) => {
  if (region) {
    return region;
  }
  return process.env["AWS_REGION"] ?? process.env["AWS_DEFAULT_REGION"] ?? "us-east-1";
};

const provideCredentials = async () => {
  let { accessKeyId, secretAccessKey, sessionToken } = await defaultCredentialsProvider().catch((err) => {
    // console.debug(`[node provideCredentials defaultCredentialsProvider] ${err}`);
    return Promise.reject({ tag: "credentials-not-loaded" });
  });
  let expiryAfter: bigint | undefined;
  if (!sessionToken) {
    try {
      const command = new GetSessionTokenCommand({
        DurationSeconds: 3600,
      });
      const { Credentials } = await client.send(command);
      accessKeyId = Credentials!.AccessKeyId!;
      secretAccessKey = Credentials!.SecretAccessKey!;
      sessionToken = Credentials!.SessionToken!;
      if (Credentials?.Expiration) {
        expiryAfter = BigInt(Credentials.Expiration.valueOf());
      }
    } catch (err) {
      // console.debug(`[node provideCredentials getSessionToken] ${err}`);
      if (
        err &&
        typeof err === "object" &&
        "name" in err &&
        ["InvalidClientTokenId", "SignatureDoesNotMatch"].includes(err.name as string)
      ) {
        throw { tag: "provider-error" };
      }
    }
  }

  return {
    accessKeyId,
    secretAccessKey,
    sessionToken,
    expiryAfter,
  };
};

export const initialize = async (
  service: string | undefined,
  providers: ImportObject["component:providers-adapter/providers"],
  config: Partial<WASIShimConfig> = {}
): Promise<Root> => {
  const dir = resolveComponentDir(service);
  const { instantiate } = await loadComponentModule(dir);

  config.sandbox = {
    preopens: {
      "/tmp": "/tmp",
    },
    env: {},
    args: ["aws", ...process.argv.slice(2)],
    enableNetwork: true,
    ...config.sandbox,
  };

  const wasiShim = new WASIShim(config);
  const importObject = wasiShim.getImportObject();
  return await instantiate(compileCoreFor(dir), {
    ...importObject,
    ["component:providers-adapter/providers"]: providers,
  } as any);
};

const topLevelArg = process.argv[2];
if (topLevelArg === undefined || topLevelArg === "--help" || topLevelArg === "-h" || topLevelArg === "help") {
  console.log(topLevelHelp());
  process.exit(0);
}
if (topLevelArg === "--version" || topLevelArg === "-V") {
  console.log(AWS_CLI_VERSION);
  process.exit(0);
}

const command = await initialize(process.argv[2], {
  provideCredentials,
  provideRegion,
});
await command.run.run();
