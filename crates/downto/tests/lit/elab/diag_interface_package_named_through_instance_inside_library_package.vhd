-- An interface package that names its own package through an instance of the
-- library package around it, declared in that package (LRM 4.9, 6.5.5), is
-- not followed where that package is the generic of a design entity.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: s: work.sub(a)
-- CHECK-NEXT: generic r : ?
-- CHECK-NEXT: generic r2 : ?
-- CHECK-NEXT: error[DT0218]: package work.h is instantiated inside itself
-- CHECK-NEXT: error[DT0213]: mm is used before its declaration
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package h is
  generic (k : integer := 1);
  package i is new h;
  package m is
    generic (package ip is new i.m generic map (<>));
    constant c : integer := ip.c;
  end package;
end package;
entity sub is
  generic (package r is new work.h generic map (<>); package r2 is new r.m generic map (<>));
end entity;
architecture a of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
  package hh is new work.h;
  package mm is new hh.m generic map (ip => mm);
begin
  s : entity work.sub generic map (hh, mm);
end architecture;
