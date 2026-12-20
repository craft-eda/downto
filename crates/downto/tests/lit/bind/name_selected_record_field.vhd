-- A selected name whose prefix denotes an object or a function call of a
-- record type selects an element (LRM 8.3). Element names depend on the
-- prefix type, so the bind stage defers them.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 153..154 e -> work.e@entity
-- CHECK-NEXT: 171..174 bit -> std.standard.bit@type
-- CHECK-NEXT: 189..193 work -> work@library
-- CHECK-NEXT: 194..197 pkg -> work.pkg@package
-- CHECK-NEXT: 198..201 rec -> work.pkg.rec@type
-- CHECK-NEXT: 217..218 r -> work.e(a).r@signal
-- CHECK-NEXT: 219..220 f -> deferred(field)
-- CHECK-NEXT: 230..231 s -> work.e(a).s@signal
-- CHECK-NEXT: 235..236 r -> work.e(a).r@signal
-- CHECK-NEXT: 237..238 f -> deferred(field)
-- CHECK-NEXT: 242..243 s -> work.e(a).s@signal
-- CHECK-NEXT: 247..251 work -> work@library
-- CHECK-NEXT: 252..255 pkg -> work.pkg@package
-- CHECK-NEXT: 256..258 fn -> work.pkg.fn@function
-- CHECK-NEXT: 259..260 s -> work.e(a).s@signal
-- CHECK-NEXT: 262..263 f -> deferred(field)
-- CHECK-NEXT: 267..268 s -> work.e(a).s@signal
-- CHECK-NEXT: 272..274 rf -> work.e(a).rf@alias
-- FILE: e.vhd
package pkg is
  type rec is record
    f : bit;
  end record;
  function fn(x : bit) return rec;
end package;
entity e is
end entity;
architecture a of e is
  signal s : bit;
  signal r : work.pkg.rec;
  alias rf is r.f;
begin
  s <= r.f;
  s <= work.pkg.fn(s).f;
  s <= rf;
end architecture;
