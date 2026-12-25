-- Packages that instantiate each other in one direction only, more than once
-- and at any depth, have instances with an end (LRM 4.9), so --strict
-- reports none. An interface package declares no instance (LRM 6.5.5).
-- RUN: downto bind --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package c is
  generic (k : integer);
end package;
package b is
  generic (k : integer);
end package;
package a is
  generic (k : integer);
end package;
package body a is
  package i is new work.b generic map (k => 1);
  package j is new work.c generic map (k => 1);
end package body;
package body b is
  package i is new work.c generic map (k => 1);
end package body;
package body c is
  package n is
    generic (package q is new work.a generic map (<>));
  end package n;
end package body;
package ia is new work.a generic map (k => 1);
