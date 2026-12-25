-- An uninstantiated package can be instantiated, and named by an interface
-- package, through an alias outside itself and its body (LRM 4.9, 6.5.5,
-- 6.6.1).
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (k : integer);
end package;
package h is
  generic (k : integer);
  alias g2 is work.g;
  alias g3 is g2;
  package i is new g2 generic map (k => k);
  package n is
    generic (package q is new g3 generic map (<>));
  end package n;
end package;
package body h is
  package j is new g3 generic map (k => 2);
end package body;
