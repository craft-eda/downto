-- A character literal is an enumeration literal of every visible type that
-- declares it (LRM 5.2.2.1, 15.6): '1' of BIT, CHARACTER and the two local
-- types, and 'a' of CHARACTER and the local type.
-- RUN: downto bind --candidates --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 116..120 hexd -> work.e(a).hexd@type
-- CHECK-NEXT: 124..127 'a' -> overloaded(2)
-- CHECK-NEXT: std.standard.'a'@literal
-- CHECK-NEXT: work.e(a).'a'@literal
-- CHECK-NEXT: 144..153 character -> std.standard.character@type
-- CHECK-NEXT: 157..160 '1' -> overloaded(4)
-- CHECK-NEXT: std.standard.'1'[1]@literal
-- CHECK-NEXT: std.standard.'1'[2]@literal
-- CHECK-NEXT: work.e(a).'1'[1]@literal
-- CHECK-NEXT: work.e(a).'1'[2]@literal
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type flag is ('0', '1');
  type hexd is ('1', 'a');
  constant h : hexd := 'a';
  constant c : character := '1';
begin
end architecture;
