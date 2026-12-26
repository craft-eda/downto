-- An interface package named through an instance that is declared inside its
-- own package (LRM 4.9) is not followed: through that instance twice (deep),
-- where it names a package declared after it, whose generic leads back
-- (ahead), through an instance that is named through the first (inner), and
-- in a library package that names itself through its library (lib, LRM 13.5).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: s: work.sub(a)
-- CHECK-NEXT: generic a : ?
-- CHECK-NEXT: generic b : ?
-- CHECK-NEXT: generic c : ?
-- CHECK-NEXT: generic d : ?
-- CHECK-NEXT: error[DT0218]: package h is instantiated inside itself
-- CHECK-NEXT: error[DT0351]: generic ip has no actual and no default
-- CHECK-NEXT: error[DT0218]: package h is instantiated inside itself
-- CHECK-NEXT: error[DT0351]: generic ip has no actual and no default
-- CHECK-NEXT: error[DT0218]: package h is instantiated inside itself
-- CHECK-NEXT: error[DT0351]: generic ip has no actual and no default
-- CHECK-NEXT: error[DT0211]: design unit work.lib depends on itself
-- CHECK-NEXT: error[DT0351]: generic ip has no actual and no default
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package deep is
  package h is
    generic (k : integer := 1);
    package i is new h;
    package m is
      generic (package ip is new i.i.m generic map (<>));
    end package;
  end package;
  package hh is new h;
  package mm is new hh.m;
end package;
package ahead is
  package h is
    generic (k : integer := 1);
    package i is new h;
    package m is
      generic (package ip is new i.m2 generic map (<>));
    end package;
    package m2 is
      generic (package jp is new m generic map (<>));
    end package;
  end package;
  package hh is new h;
  package mm is new hh.m;
end package;
package inner is
  package h is
    generic (k : integer := 1);
    package i is new h;
    package g is
      generic (z : integer := 1);
      package j is new i.g;
      package m is
        generic (package ip is new j.m generic map (<>));
      end package;
    end package;
    package gg is new g;
  end package;
  package hh is new h;
  package mm is new hh.gg.m;
end package;
package lib is
  generic (k : integer := 1);
  package i is new work.lib;
  package m is
    generic (package ip is new i.i.m generic map (<>));
  end package;
end package;
package lib1 is new work.lib;
package lib2 is new work.lib1.m;
entity sub is
  generic (package a is new work.deep.hh.m generic map (<>);
           package b is new work.ahead.hh.m generic map (<>);
           package c is new work.inner.hh.gg.m generic map (<>);
           package d is new work.lib1.m generic map (<>));
end entity;
architecture a of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
begin
  s : entity work.sub generic map (work.deep.mm, work.ahead.mm, work.inner.mm, work.lib2);
end architecture;
