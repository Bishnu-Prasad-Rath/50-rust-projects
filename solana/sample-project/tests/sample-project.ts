const anchor = require("@anchor-lang/core");

const main = async () => {
  console.log("Starting test");

  // local() avoids the ANCHOR_PROVIDER_URL error
  const provider = anchor.AnchorProvider.local();
  anchor.setProvider(provider);

  // Use your actual program workspace name from Anchor.toml
  const program = anchor.workspace.sampleProject;
// or anchor.workspace.sampleProject depending on Anchor 1.x key casing

  // Anchor 1.x syntax (rpc.xxx is removed)
  const tx = await program.methods.testFunction().rpc();

  console.log("Your transaction signature : ", tx);
};

const runMain = async () => {
  try {
    await main();
    process.exit(0);
  } catch (error) {
    console.error(error);
    process.exit(1);
  }
};

runMain();
