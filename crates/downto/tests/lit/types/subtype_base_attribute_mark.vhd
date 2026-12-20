-- T'BASE denotes the base type of T and is allowed as a prefix of another
-- attribute only; 'SUBTYPE of an object denotes its subtype (LRM 16.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.c : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: subtype work.p.same : std.standard.natural (base std.standard.integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : natural := 3;
  subtype same is c'subtype;
end;
