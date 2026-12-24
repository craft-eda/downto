-- A package instantiation is equivalent to a generic-mapped package with the
-- text of the uninstantiated package, where the name of that package denotes
-- the generic-mapped one (LRM 4.9). So a package that instantiates itself,
-- in its declaration, its body or a subprogram of its body, instantiates a
-- package that is not uninstantiated. Named through its library in its own
-- declaration, the design unit depends on itself.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:122..123: error[DT0218]: package work.g is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK: t.vhd:198..199: error[DT0218]: package work.g is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK: t.vhd:337..338: error[DT0218]: package work.h is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK: t.vhd:436..437: error[DT0211]: design unit work.d depends on itself
-- CHECK: t.vhd:637..638: error[DT0218]: package n is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (k : integer);
  function f return integer;
end package;
package body g is
  package i is new work.g generic map (k => 1);
  function f return integer is
    package j is new g generic map (k => 2);
  begin
    return j.f;
  end function;
end package body;
package h is
  generic (k : integer);
  package i is new h generic map (k => 1);
end package;
package d is
  generic (k : integer);
  package i is new work.d generic map (k => 1);
end package;
entity e is
end entity;
architecture a of e is
  package n is
    generic (k : integer);
    procedure q;
  end package n;
  package body n is
    package i is new n generic map (k => 1);
    procedure q is
    begin
    end procedure;
  end package body n;
begin
end architecture;
