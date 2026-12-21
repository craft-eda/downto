-- An uninstantiated subprogram cannot be called outside itself; only its
-- instances can (LRM 4.2.1). The rest of the expression is deferred,
-- not reported again. NVC rejects it; GHDL 6.1.0 crashes on it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK: 221..226 ident : error
-- CHECK: 257..271 ident_bit('1') : std.standard.bit via work.u.ident_bit
-- CHECK: t.vhd:221..226: error[DT0353]: ident is an uninstantiated subprogram: only an instance of it may be called (LRM 4.2.1)
-- CHECK-NOT: error
-- FILE: t.vhd
package u is
  function ident generic (type t) parameter (x : t) return t;
  function ident_int is new ident generic map (t => integer);
  function ident_bit is new ident generic map (t => bit);
  constant c : integer := ident(3) + 1;
  constant b : bit := ident_bit('1');
end package;
