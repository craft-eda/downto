-- A cycle through an incomplete type (LRM 5.4.2) that passes through
-- a subtype declared by 'ELEMENT of an array type is reported once (DT0306);
-- the declarations defined through it are of unknown class, so their
-- attributes report nothing more (LRM 9.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type work.p.a : incomplete
-- CHECK-NEXT:   type work.p.b : array (0 to 1 : std.standard.integer) of work.p.a
-- CHECK-NEXT:     implicit "=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT:     implicit "&" [work.p.b, work.p.a return work.p.b]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.b return work.p.b]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.a return work.p.b]
-- CHECK-NEXT:   subtype work.p.s : work.p.a
-- CHECK-NEXT:   type work.p.a : array (0 to 1 : std.standard.integer) of work.p.s (base work.p.a'base)
-- CHECK-NEXT:     implicit "=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT:     implicit "&" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT:   type work.p.rg : integer range 0 to a'length
-- CHECK-NEXT:     implicit "=" [work.p.rg, work.p.rg return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.rg, work.p.rg return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.p.rg, work.p.rg return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.p.rg, work.p.rg return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.p.rg, work.p.rg return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.p.rg, work.p.rg return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.p.rg, work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit maximum [work.p.rg, work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit to_string [work.p.rg return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.p.rg, work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "-" [work.p.rg, work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "+" [work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "-" [work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "abs" [work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "*" [work.p.rg, work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "/" [work.p.rg, work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "mod" [work.p.rg, work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "rem" [work.p.rg, work.p.rg return work.p.rg]
-- CHECK-NEXT:     implicit "**" [work.p.rg, std.standard.integer return work.p.rg]
-- CHECK-NEXT:   constant work.p.k : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT:   type work.p.rk : integer range 0 to k
-- CHECK-NEXT:     implicit "=" [work.p.rk, work.p.rk return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.rk, work.p.rk return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.p.rk, work.p.rk return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.p.rk, work.p.rk return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.p.rk, work.p.rk return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.p.rk, work.p.rk return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.p.rk, work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit maximum [work.p.rk, work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit to_string [work.p.rk return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.p.rk, work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "-" [work.p.rk, work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "+" [work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "-" [work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "abs" [work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "*" [work.p.rk, work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "/" [work.p.rk, work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "mod" [work.p.rk, work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "rem" [work.p.rk, work.p.rk return work.p.rk]
-- CHECK-NEXT:     implicit "**" [work.p.rk, std.standard.integer return work.p.rk]
-- CHECK-NEXT:   type work.p.rb : integer range 0 to b'length
-- CHECK-NEXT:     implicit "=" [work.p.rb, work.p.rb return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.p.rb, work.p.rb return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.p.rb, work.p.rb return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.p.rb, work.p.rb return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.p.rb, work.p.rb return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.p.rb, work.p.rb return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.p.rb, work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit maximum [work.p.rb, work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit to_string [work.p.rb return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.p.rb, work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "-" [work.p.rb, work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "+" [work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "-" [work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "abs" [work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "*" [work.p.rb, work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "/" [work.p.rb, work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "mod" [work.p.rb, work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "rem" [work.p.rb, work.p.rb return work.p.rb]
-- CHECK-NEXT:     implicit "**" [work.p.rb, std.standard.integer return work.p.rb]
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  subtype s is b'element;
  type a is array (0 to 1) of s;
  type rg is range 0 to a'length;
  constant k : natural := a'length;
  type rk is range 0 to k;
  type rb is range 0 to b'length;
end;
