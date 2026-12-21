-- The signature in an entity designator matches exactly one subprogram
-- or enumeration literal (LRM 7.2, 4.5.3); both reference tools reject
-- a signature no literal matches.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 151..154 "1" : std.standard.string
-- CHECK-NEXT: t.vhd:112..116: error[DT0331]: no subprogram or enumeration literal run of this declarative part matches the signature
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type state is (idle, run);
  type mode is (off, on_mode);
  attribute code : string;
  attribute code of run [return mode] : literal is "1";
end;
