-- In a block, p denotes i1 (LRM 6.5.5), so an instance of i2.s is no instance
-- of p.s (LRM 4.9, 6.5.7.2), whatever the values of the generics are. Nor does
-- a generic map with i2.t match one with p.t.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT: t.vhd:902..904: error[DT0350]: j2 is not an instance of the package of generic r (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:996..998: error[DT0350]: the actual of generic e in h2 does not match the generic map of generic r (LRM 6.5.7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (n : integer);
  type t is (lo, hi);
  package s is
    generic (m : integer);
  end package;
end package;
package h is
  generic (type e);
end package;
entity top is
end entity;
architecture rtl of top is
  package i1 is new work.g generic map (n => 4);
  package i2 is new work.g generic map (n => 4);
  package j1 is new i1.s generic map (m => 5);
  package j2 is new i2.s generic map (m => 5);
  package h1 is new work.h generic map (e => i1.t);
  package h2 is new work.h generic map (e => i2.t);
begin
  b : block
    generic (package p is new work.g generic map (<>));
    generic map (p => i1);
    package t is
      generic (package r is new p.s generic map (<>));
    end package;
    package v is
      generic (package r is new work.h generic map (e => p.t));
    end package;
    package u1 is new t generic map (r => j1);
    package u2 is new t generic map (r => j2);
    package v1 is new v generic map (r => h1);
    package v2 is new v generic map (r => h2);
  begin
  end block;
end architecture;
