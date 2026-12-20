-- Attribute declarations and specifications with entity name lists, all and others.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 attribute size : natural
-- CHECK-NEXT: 1 attribute size of a, b : signal is 8
-- CHECK-NEXT: 2 attribute size of all : constant is 1
-- CHECK-NEXT: 3 attribute size of others : type is 0
-- CHECK-NEXT: 4 attribute size of "+"[integer return integer] : function is 2
-- CHECK-NEXT: 5 attribute size of 'x' : literal is 3
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  attribute size : natural;
  attribute size of a, b : signal is 8;
  attribute size of all : constant is 1;
  attribute size of others : type is 0;
  attribute size of "+" [integer return integer] : function is 2;
  attribute size of 'x' : literal is 3;
end package;
