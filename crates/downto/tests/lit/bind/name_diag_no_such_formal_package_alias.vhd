-- The generic map of an instance made through an alias of an uninstantiated
-- package names the generics of that package (LRM 6.6.3, 6.5.7.1): kk is none
-- of them. An operator symbol names a generic function in a map, so one that
-- names none is an error too.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:247..249: error[DT0219]: kk is not a formal of package work.g
-- CHECK-NEXT: t.vhd:296..299: error[DT0219]: "-" is not a formal of package work.o
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (k : integer := 9);
end package;
package o is
  generic (function "+"(l, r : integer) return integer);
end package;
entity top is
end entity;
architecture rtl of top is
  alias a is work.g;
  package x is new a generic map (kk => 3);
  package y is new work.o generic map ("-" => "*");
begin
end architecture;
