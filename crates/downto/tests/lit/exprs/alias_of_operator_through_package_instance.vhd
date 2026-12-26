-- An alias of a predefined operator of an array of a generic type denotes the
-- same operator of the array in an instance of the generic package (LRM 4.9,
-- 6.6.3, 9.2.5), also where the generic package declares an instance whose
-- actual is a type of its own.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.gi.cat((1, 2), (3, 4)) : work.gi.arr via implicit "&" [work.gi.arr, work.gi.arr] of work.gi.arr
-- CHECK: work.gi.same(a, a) : std.standard.boolean via implicit "=" [work.gi.arr, work.gi.arr] of work.gi.arr
-- CHECK: : work.around.k.arr via implicit "&" [work.around.k.arr, work.around.k.arr] of work.around.k.arr
-- CHECK: work.gg.k.cat(work.gg.two, work.gg.two) : work.gg.k.arr via implicit "&" [work.gg.k.arr, work.gg.k.arr] of work.gg.k.arr
-- CHECK: work.gg.l.cat("ab", "cd") : work.gg.l.arr via implicit "&" [work.gg.l.arr, work.gg.l.arr] of work.gg.l.arr
-- FILE: t.vhd
package g is
  generic (type t);
  type arr is array (natural range <>) of t;
  alias cat is "&"[arr, arr return arr];
  alias same is "="[arr, arr return boolean];
end package;
package around is
  type col is (red, green);
  package k is new work.g generic map (t => col);
end package;
package gen is
  generic (type e);
  type col is (red, green);
  package k is new work.g generic map (t => col);
  package l is new work.g generic map (t => e);
  constant two : k.arr := (red, green);
end package;
package gi is new work.g generic map (t => integer);
package gg is new work.gen generic map (e => character);
package u is
  constant a : work.gi.arr := work.gi.cat((1, 2), (3, 4));
  constant b : boolean := work.gi.same(a, a);
  constant c : work.around.k.arr := work.around.k.cat((0 => work.around.red), (0 => work.around.green));
  constant d : work.gg.k.arr := work.gg.k.cat(work.gg.two, work.gg.two);
  constant e : work.gg.l.arr := work.gg.l.cat("ab", "cd");
end package;
