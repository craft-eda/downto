-- The actual of a generic subprogram may be a predefined attribute that
-- denotes a function, such as 'IMAGE or 'SUCC (LRM 6.5.7.2). Its profile
-- is left to attribute typing, so it is deferred. GHDL 6.1.0 rejects it
-- and NVC 1.23.1 stops with an internal error; the text allows it.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 349..362 integer'image : deferred (attribute)
-- CHECK-NEXT: 349..356 integer : deferred (attribute)
-- CHECK-NEXT: 371..383 integer'succ : deferred (attribute)
-- CHECK-NEXT: 371..378 integer : deferred (attribute)
-- CHECK-NEXT: 411..420 a.show(3) : std.standard.string via work.u.a.show
-- CHECK-NEXT: 418..419 3 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t; function img(x : t) return string; function nxt(x : t) return t);
  function show(x : t) return string;
end package;
package body gp is
  function show(x : t) return string is
  begin
    return img(nxt(x));
  end function;
end package body;
package u is
  package a is new work.gp generic map (t => integer, img => integer'image, nxt => integer'succ);
  constant s : string := a.show(3);
end package;
