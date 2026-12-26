-- A package that instantiates itself is an error (LRM 4.9), and its instance
-- i has no end. The interface package ip is in the package m that it names
-- through i, so elaboration does not follow it where m is the package of a
-- generic of a block (LRM 6.5.5).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: b: block
-- CHECK-NEXT: generic r : ?
-- CHECK-NEXT: error[DT0218]: package h is instantiated inside itself
-- CHECK-NEXT: error[DT0351]: generic ip has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
entity top is end entity;
architecture x of top is
  package h is
    generic (k : integer := 1);
    package i is new h;
    package m is
      generic (package ip is new i.m generic map (<>));
    end package;
  end package;
  package hh is new h;
  package mm is new hh.m;
begin
  b : block is
    generic (package r is new hh.m generic map (<>));
    generic map (r => mm);
  begin
  end block;
end architecture;
