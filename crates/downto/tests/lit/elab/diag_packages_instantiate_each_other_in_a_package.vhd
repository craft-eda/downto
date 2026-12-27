-- An instance of h in g, and one of g in h, in the declarations of a package h
-- that stands in g: each instance of g holds another one, which is an error
-- where it is written (LRM 4.9). The names go on through both.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT: s: work.sub(a)
-- CHECK-NEXT: generic a : ?
-- CHECK-NEXT: t.vhd:134..135: error[DT0218]: package g is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:341..348: error[DT0351]: generic ip has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  package g is
    generic (k : integer := 1);
    package h is
      generic (z : integer := 1);
      package i is new g;
      package m is
        generic (package ip is new i.hh.i.hh.m generic map (<>));
      end package;
    end package;
    package hh is new h;
  end package;
  package gg is new g;
  package mm is new gg.hh.m;
end package;
entity sub is
  generic (package a is new work.p.gg.hh.m generic map (<>));
end entity;
architecture a of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
begin
  s : entity work.sub generic map (work.p.mm);
end architecture;
