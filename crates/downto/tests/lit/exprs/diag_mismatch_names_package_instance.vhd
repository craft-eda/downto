-- Types declared by instances of one generic package share their
-- declaration, so a mismatch between them also names the instance each
-- type belongs to: a design unit that is a package instance (work.ints)
-- and one declared in a package (locals). Every instance declares types of
-- its own (LRM 4.9, 5.1), so both constants are errors.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:337..338: error[DT0302]: expression of type ints.item where type locals.item is required
-- CHECK-NEXT: t.vhd:50..54: note: required type declared here
-- CHECK-NEXT: t.vhd:201..207: note: required type is a type of this package instance
-- CHECK-NEXT: t.vhd:121..125: note: type of the expression is a type of this package instance
-- CHECK-NEXT: t.vhd:373..374: error[DT0302]: expression of type locals.item where type ints.item is required
-- CHECK-NEXT: t.vhd:50..54: note: required type declared here
-- CHECK-NEXT: t.vhd:121..125: note: required type is a type of this package instance
-- CHECK-NEXT: t.vhd:201..207: note: type of the expression is a type of this package instance
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package stack is
  generic (type element);
  type item is record
    value : element;
  end record;
end package;
package ints is new work.stack generic map (element => integer);
package u is
  package locals is new work.stack generic map (element => integer);
  constant a : work.ints.item := (value => 1);
  constant b : locals.item := a;
  constant c : work.ints.item := b;
end package;
