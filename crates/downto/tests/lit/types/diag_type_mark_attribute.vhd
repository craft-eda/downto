-- An attribute name as a type mark: 'BASE stands only as the prefix of
-- another attribute (LRM 16.2.2), 'ELEMENT needs an array prefix (LRM
-- 16.2.3), and a formal generic type has no class in the unit that
-- declares it (LRM 6.5.3), so neither it nor its object is such a prefix.
-- GHDL 6.1.0 rejects every one; NVC 1.23.1 rejects the 'ELEMENT marks only.
-- type_mark_attribute.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:48..60: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NEXT: t.vhd:77..89: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NEXT: t.vhd:112..121: error[DT0330]: attribute 'element needs an array prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:139..154: error[DT0330]: the prefix of 'element must be an array, not integer type integer
-- CHECK-NEXT: t.vhd:250..259: error[DT0330]: attribute 'element needs an array prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (type t);
  subtype s is integer'base;
  constant c : integer'base := 0;
  subtype e1 is t'element;
  subtype e2 is integer'element;
  procedure p(x : t);
end package;
package body g is
  procedure p(x : t) is
    variable e : x'element;
  begin
  end procedure;
end package body;
