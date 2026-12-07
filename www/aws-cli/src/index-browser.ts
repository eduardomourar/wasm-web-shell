import { WASIShim } from "@bytecodealliance/preview2-shim/instantiation";
import type { instantiate, ImportObject, Root } from "../component/s3/aws.js";

type WASIShimConfig = NonNullable<ConstructorParameters<typeof WASIShim>[0]>;
type Instantiate = typeof instantiate;

// Every AWS service is its own component, each transpiled into its own
// directory (see packages/wasi-engine/build.rs) so the browser only fetches
// the one matching the invoked service. s3api shares the s3 component (one
// SDK client). Keep in sync with SERVICES in wasi-engine/src/main.rs.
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
// directly by the caller (see aws-command.ts) instead of being delegated to
// a guest. Keep in sync with print_help in wasi-engine/src/main.rs.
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

// Bundlers need a statically analyzable import() per directory to code-split
// correctly, so this can't be a single computed template literal.
const loadComponentModule = (dir: string): Promise<{ instantiate: Instantiate }> => {
  switch (dir) {
    case "apigatewayv2":
      return import("../component/apigatewayv2/aws.js");
    case "athena":
      return import("../component/athena/aws.js");
    case "cloudfront":
      return import("../component/cloudfront/aws.js");
    case "cloudtrail":
      return import("../component/cloudtrail/aws.js");
    case "cloudwatch":
      return import("../component/cloudwatch/aws.js");
    case "cognito-idp":
      return import("../component/cognito-idp/aws.js");
    case "configservice":
      return import("../component/configservice/aws.js");
    case "dynamodb":
      return import("../component/dynamodb/aws.js");
    case "ec2":
      return import("../component/ec2/aws.js");
    case "ecs":
      return import("../component/ecs/aws.js");
    case "efs":
      return import("../component/efs/aws.js");
    case "eks":
      return import("../component/eks/aws.js");
    case "elasticache":
      return import("../component/elasticache/aws.js");
    case "elbv2":
      return import("../component/elbv2/aws.js");
    case "events":
      return import("../component/events/aws.js");
    case "glacier":
      return import("../component/glacier/aws.js");
    case "iam":
      return import("../component/iam/aws.js");
    case "kms":
      return import("../component/kms/aws.js");
    case "lambda":
      return import("../component/lambda/aws.js");
    case "logs":
      return import("../component/logs/aws.js");
    case "rds":
      return import("../component/rds/aws.js");
    case "redshift":
      return import("../component/redshift/aws.js");
    case "route53":
      return import("../component/route53/aws.js");
    case "s3":
      return import("../component/s3/aws.js");
    case "secretsmanager":
      return import("../component/secretsmanager/aws.js");
    case "sns":
      return import("../component/sns/aws.js");
    case "sqs":
      return import("../component/sqs/aws.js");
    case "ssm":
      return import("../component/ssm/aws.js");
    case "sts":
      return import("../component/sts/aws.js");
    default:
      throw new Error(`Unknown or missing AWS service directory: ${dir}`);
  }
};

// The generated bindings call this with just a bare filename (e.g.
// "aws.core.wasm"), and every service's core module is named identically, so
// the fetch must be anchored to this service's own directory — otherwise it
// collides with whichever other service's core wasm the dev/extension build
// happened to serve at that bare path (see webpack.config.js's
// CopyWebpackPlugin, which copies every service's same-named core wasm into
// one flat output directory, each under its own subfolder).
const compileCoreFor = (dir: string): Parameters<Instantiate>[0] => {
  return async (url) => {
    return fetch(`${dir}/${url}`).then(WebAssembly.compileStreaming);
  };
};

export const initialize = async (
  service: string | undefined,
  providers: ImportObject["component:providers-adapter/providers"],
  config: Partial<WASIShimConfig> = {}
): Promise<Root> => {
  const dir = resolveComponentDir(service);
  const { instantiate } = await loadComponentModule(dir);
  const limitedShim = new WASIShim(config);
  const importObject = limitedShim.getImportObject();
  return await instantiate(compileCoreFor(dir), {
    ...importObject,
    ["component:providers-adapter/providers"]: providers,
  } as any);
};
