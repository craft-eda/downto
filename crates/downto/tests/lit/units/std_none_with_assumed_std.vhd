-- --assume-lib still applies when STD is not bundled.
-- RUN: downto units --std=none --assume-lib std e.vhd | FileCheck %s
-- CHECK: work.e entity
-- CHECK-NEXT: external std.standard
-- CHECK-NEXT: order work.e
-- FILE: e.vhd
entity e is
end;
