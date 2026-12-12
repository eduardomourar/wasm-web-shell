import { WASIShim } from "@bytecodealliance/preview2-shim/instantiation";
import type { instantiate, ImportObject, Root } from "../component/s3/aws.js";

type WASIShimConfig = NonNullable<ConstructorParameters<typeof WASIShim>[0]>;
type Instantiate = typeof instantiate;

// Every AWS service is its own component, each transpiled into its own
// directory (see packages/wasi-engine/build.rs) so the browser only fetches
// the one matching the invoked service. s3api shares the s3 component (one
// SDK client). Keep in sync with SERVICES in wasi-engine/src/main.rs.
const SERVICES = new Set([
  "acm",
  "apigateway",
  "apigatewayv2",
  "appconfig",
  "application-autoscaling",
  "athena",
  "cloudformation",
  "cloudfront",
  "cloudtrail",
  "cloudwatch",
  "codebuild",
  "cognito-idp",
  "configservice",
  "dsql",
  "dynamodb",
  "ec2",
  "ecr",
  "ecs",
  "efs",
  "eks",
  "elasticache",
  "elbv2",
  "events",
  "glacier",
  "iam",
  "kinesis",
  "kms",
  "lambda",
  "logs",
  "opensearch",
  "payment-cryptography",
  "rds",
  "redshift",
  "route53",
  "s3",
  "sagemaker",
  "scheduler",
  "secretsmanager",
  "ses",
  "sns",
  "sqs",
  "ssm",
  "stepfunctions",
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
    case "acm":
      return import("../component/acm/aws.js");
    case "apigateway":
      return import("../component/apigateway/aws.js");
    case "apigatewayv2":
      return import("../component/apigatewayv2/aws.js");
    case "appconfig":
      return import("../component/appconfig/aws.js");
    case "application-autoscaling":
      return import("../component/application-autoscaling/aws.js");
    case "athena":
      return import("../component/athena/aws.js");
    case "cloudformation":
      return import("../component/cloudformation/aws.js");
    case "cloudfront":
      return import("../component/cloudfront/aws.js");
    case "cloudtrail":
      return import("../component/cloudtrail/aws.js");
    case "cloudwatch":
      return import("../component/cloudwatch/aws.js");
    case "codebuild":
      return import("../component/codebuild/aws.js");
    case "cognito-idp":
      return import("../component/cognito-idp/aws.js");
    case "configservice":
      return import("../component/configservice/aws.js");
    case "dsql":
      return import("../component/dsql/aws.js");
    case "dynamodb":
      return import("../component/dynamodb/aws.js");
    case "ec2":
      return import("../component/ec2/aws.js");
    case "ecr":
      return import("../component/ecr/aws.js");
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
    case "kinesis":
      return import("../component/kinesis/aws.js");
    case "kms":
      return import("../component/kms/aws.js");
    case "lambda":
      return import("../component/lambda/aws.js");
    case "logs":
      return import("../component/logs/aws.js");
    case "opensearch":
      return import("../component/opensearch/aws.js");
    case "payment-cryptography":
      return import("../component/payment-cryptography/aws.js");
    case "rds":
      return import("../component/rds/aws.js");
    case "redshift":
      return import("../component/redshift/aws.js");
    case "route53":
      return import("../component/route53/aws.js");
    case "s3":
      return import("../component/s3/aws.js");
    case "sagemaker":
      return import("../component/sagemaker/aws.js");
    case "scheduler":
      return import("../component/scheduler/aws.js");
    case "secretsmanager":
      return import("../component/secretsmanager/aws.js");
    case "ses":
      return import("../component/ses/aws.js");
    case "sns":
      return import("../component/sns/aws.js");
    case "sqs":
      return import("../component/sqs/aws.js");
    case "ssm":
      return import("../component/ssm/aws.js");
    case "stepfunctions":
      return import("../component/stepfunctions/aws.js");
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
