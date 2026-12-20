-- --std=bundled names the default explicitly.
-- RUN: downto units --std=bundled e.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.e entity
-- FILE: e.vhd
entity e is
end;
