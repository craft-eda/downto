-- In an instance the name of its uninstantiated package denotes the instance
-- (LRM 4.9), so i, an instance of h in h, is an error. A declaration is visible
-- from its end on (LRM 12.3), so only a name through such an instance reaches
-- one that follows, here gg, whose package holds the interface package ip that
-- is named through it. ip would be a generic of itself without end: what it
-- denotes is not known. gg is an instance, not an uninstantiated package.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT: s: work.sub(a)
-- CHECK-NEXT: generic c : ?
-- CHECK-NEXT: t.vhd:85..86: error[DT0218]: package h is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:162..166: error[DT0354]: gg is not an uninstantiated package (LRM 4.7, 4.9)
-- CHECK-NEXT: t.vhd:364..371: error[DT0351]: generic ip has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package inner is
  package h is
    generic (k : integer := 1);
    package i is new h;
    package g is
      generic (z : integer := 1);
      package j is new i.gg;
      package m is
        generic (package ip is new j.m generic map (<>));
      end package;
    end package;
    package gg is new g;
  end package;
  package hh is new h;
  package mm is new hh.gg.m;
end package;
entity sub is
  generic (package c is new work.inner.hh.gg.m generic map (<>));
end entity;
architecture a of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
begin
  s : entity work.sub generic map (work.inner.mm);
end architecture;
