{
  self.overlays.overlays.grind-python = {
    flake = true;
    value =
      final: _prev:
      let
        lib = final.lib;

        root = ../../..;

        pyproject = builtins.fromTOML (builtins.readFile (root + "/pyproject.toml"));

        problems = builtins.attrNames (
          lib.filterAttrs (_: type: type == "directory") (builtins.readDir ../../python)
        );

        # NOTE: a solution is one script on the standard library, so there is
        # nothing to build - the wrapper runs it in isolated mode, so the
        # environment cannot change what it imports
        mkProblem =
          problem:
          final.stdenvNoCC.mkDerivation {
            pname = problem;
            inherit (pyproject.project) version;

            src = lib.fileset.toSource {
              inherit root;
              fileset = ../../python + "/${problem}";
            };

            nativeBuildInputs = [ final.makeWrapper ];

            installPhase = ''
              runHook preInstall

              mkdir -p "$out/bin" "$out/share"
              cp -r "src/python/${problem}" "$out/share/${problem}"

              makeWrapper ${lib.getExe final.python3} "$out/bin/${problem}" \
                --add-flags "-I $out/share/${problem}/main.py"

              runHook postInstall
            '';

            meta = {
              inherit (pyproject.project) description;
              license = lib.licenses.mit;
              mainProgram = problem;
            };
          };
      in
      lib.genAttrs problems mkProblem;
  };
}
