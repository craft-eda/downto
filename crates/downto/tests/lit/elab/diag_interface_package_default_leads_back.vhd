-- An interface package with the defaults of its package (LRM 6.5.5) that is
-- named through an instance of the package around it, inside that package (LRM
-- 4.9), and through a package declared after it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT: s: work.sub(a)
-- CHECK-NEXT: generic a : ?
-- CHECK-NEXT: t.vhd:81..82: error[DT0218]: package g is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:333..337: error[DT0351]: generic ip has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  package g is
    generic (k : integer := 1);
    package i is new g;
    package m is
      generic (package ip is new i.later generic map (default));
    end package;
    package later is
      generic (package jp is new m generic map (<>));
    end package;
  end package;
  package gg is new g;
  package mm is new gg.m;
end package;
entity sub is
  generic (package a is new work.p.gg.m generic map (<>));
end entity;
architecture a of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
begin
  s : entity work.sub generic map (work.p.mm);
end architecture;
