-- Verification units are not design units of the index and are not lowered.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- FILE: e.vhd
vunit v (e) {
  assert always true;
}
entity e is
end entity;
