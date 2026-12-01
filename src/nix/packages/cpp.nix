{
  self.overlays.overlays.grind-cpp = {
    flake = true;
    value =
      final: _prev:
      let
        lib = final.lib;

        root = ../../..;

        problems = builtins.attrNames (
          lib.filterAttrs (_: type: type == "directory") (builtins.readDir ../../cpp)
        );

        mkProblem =
          problem:
          final.stdenv.mkDerivation {
            name = problem;

            # NOTE: CMake finds the problems by looking at the directories, so
            # with only this one in the source it builds only this one
            src = lib.fileset.toSource {
              inherit root;
              fileset = lib.fileset.unions [
                (root + "/CMakeLists.txt")
                (../../cpp + "/${problem}")
              ];
            };

            nativeBuildInputs = [
              final.cmake
              final.ninja
            ];

            # NOTE: the tests run in the dev shell checks, against the checkout,
            # so the package does not need doctest
            cmakeFlags = [ (lib.cmakeBool "GRIND_TESTS" false) ];

            ninjaFlags = [ problem ];

            installPhase = ''
              runHook preInstall

              install -Dm755 "${problem}" "$out/bin/${problem}"

              runHook postInstall
            '';

            meta = {
              description = "C++ solution to a small coding problem";
              license = lib.licenses.mit;
              mainProgram = problem;
            };
          };
      in
      lib.genAttrs problems mkProblem;
  };
}
