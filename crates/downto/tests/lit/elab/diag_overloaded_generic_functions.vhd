-- With two generic functions of one designator, an actual that conforms to
-- neither is an error (LRM 6.5.7.2, 4.10), and so are two actuals for the same
-- one (LRM 6.5.7.2).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0352]: generic "-" is associated more than once (LRM 6.5.7.2)
-- CHECK: error[DT0350]: no visible subprogram "and" has a profile conforming to generic "-" (LRM 6.5.6.2, 4.10)
-- CHECK-NOT: error
-- FILE: t.vhd
package ub is
  generic (function "-"(l : integer) return integer;
           function "-"(l, r : integer) return integer);
end package;
entity top is end entity;
architecture rtl of top is
  package p is new work.ub generic map ("-" => "abs", "-" => "*", "-" => "mod");
  package q is new work.ub generic map ("-" => "abs", "-" => "and");
begin
end architecture;
