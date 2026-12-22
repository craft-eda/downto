-- A name of a declaration of a package instance is classified in the
-- declarative part that holds the instantiation too: a bound of an integer
-- type definition must be locally static (LRM 5.2.3.1), which a formal
-- generic constant with a locally static actual is (`pl.W`, LRM 9.4.2 c)
-- and one left to its default is not (`pd.W`, LRM 6.5.7.2, 9.4.3 c).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   152..153 2 : local
-- CHECK-NEXT:   type tl : subtype local
-- CHECK-NEXT:   204..213 0 to pl.W : local
-- CHECK-NEXT:   204..205 0 : local
-- CHECK-NEXT:   209..213 pl.W : local
-- CHECK-NEXT:   type td : subtype global
-- CHECK-NEXT:   234..243 0 to pd.W : global
-- CHECK-NEXT:   234..235 0 : local
-- CHECK-NEXT:   239..243 pd.W : global
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   49..50 4 : local
-- CHECK-NEXT: t.vhd:239..243: error[DT0386]: a bound of an integer type definition is only globally static, as w is a generic: it must be locally static (LRM 5.2.3.1, 9.4.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (constant W : natural := 4);
end package;
entity e is end;
architecture a of e is
  package pl is new work.gp generic map (W => 2);
  package pd is new work.gp;
  type tl is range 0 to pl.W;
  type td is range 0 to pd.W;
begin
end;
