-- A subprogram instantiation repeats the reserved word of the subprogram
-- it instantiates (LRM 4.4); ident is a function. NVC and GHDL reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 102..107 ident : error
-- CHECK-NEXT: 126..133 integer : deferred (association)
-- CHECK-NEXT: t.vhd:102..107: error[DT0354]: ident is a function, not a procedure: an instantiation repeats the kind of the subprogram it instantiates (LRM 4.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  function ident generic (type t) parameter (x : t) return t;
  procedure ident_p is new ident generic map (t => integer);
end package;
