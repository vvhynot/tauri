// Copyright 2019-2024 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

use std::path::{Path, PathBuf};

use crate::{
  Result,
  error::{Context, ErrorExt},
  helpers::updater_signature::verify_file,
};
use clap::Parser;
use tauri_utils::display_path;

#[derive(Debug, Parser)]
#[clap(about = "Verify a file signature")]
pub struct Options {
  /// Load the public key from a string
  #[clap(
    short = 'k',
    long,
    conflicts_with("public_key_path"),
    env = "TAURI_SIGNING_PUBLIC_KEY"
  )]
  public_key: Option<String>,
  /// Load the public key from a file
  #[clap(
    short = 'f',
    long,
    conflicts_with("public_key"),
    env = "TAURI_SIGNING_PUBLIC_KEY_PATH"
  )]
  public_key_path: Option<PathBuf>,
  /// Signature to verify, as a string
  #[clap(long, conflicts_with("signature_path"))]
  signature: Option<String>,
  /// Load the signature from a file (defaults to `<file>.sig`)
  #[clap(long, conflicts_with("signature"))]
  signature_path: Option<PathBuf>,
  /// File to verify
  file: PathBuf,
}

pub fn command(options: Options) -> Result<()> {
  let public_key = if let Some(public_key_path) = options.public_key_path {
    std::fs::read_to_string(Path::new(&public_key_path))
      .fs_context("failed to read public key file", public_key_path)?
  } else if let Some(public_key) = options.public_key {
    public_key
  } else {
    crate::error::bail!("Unable to find the public key");
  };

  let signature_path = options
    .signature_path
    .or_else(|| options.signature.is_none().then(|| options.file.with_added_extension("sig")));

  let signature = if let Some(signature_path) = signature_path {
    std::fs::read_to_string(Path::new(&signature_path))
      .fs_context("failed to read signature file", signature_path)?
  } else if let Some(signature) = options.signature {
    signature
  } else {
    crate::error::bail!("Unable to find the signature");
  };

  verify_file(&public_key, &signature, &options.file)
    .with_context(|| format!("failed to verify {}", display_path(&options.file)))?;

  println!("Signature verified successfully");

  Ok(())
}
