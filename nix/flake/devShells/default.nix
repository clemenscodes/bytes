{
  callPackage,
  host,
  rustToolchain,
}:
{
  default = callPackage ./bytes {
    inherit
      host
      rustToolchain
      ;
  };
}
