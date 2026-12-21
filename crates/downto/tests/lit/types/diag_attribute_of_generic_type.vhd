-- A generic type, in the package or entity that declares it, has no class:
-- only assignment, allocation, qualification, conversion, "=" and "/="
-- are defined for it (LRM 6.5.3). So no attribute that needs a scalar,
-- discrete, physical or array prefix applies to it or to its objects
-- (LRM 16.2.2, 16.2.3), whether through 'SUBTYPE or as a discrete range,
-- and 'POS of an object is no type prefix at all. NVC 1.23.1 and GHDL
-- 6.1.0 reject each; attribute_of_generic_type.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:214..222: error[DT0330]: attribute 'length needs an array prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:233..239: error[DT0330]: attribute 'left needs a scalar or array prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:250..257: error[DT0330]: attribute 'image needs a scalar prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:271..279: error[DT0330]: attribute 'length needs an array prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:290..295: error[DT0330]: attribute 'pos needs a discrete or physical prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:309..314: error[DT0330]: the prefix of 'pos must be a type or subtype, not an object or value
-- CHECK-NEXT: t.vhd:328..342: error[DT0330]: attribute 'high needs a scalar or array prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:357..364: error[DT0330]: attribute 'range needs an array prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:411..426: error[DT0330]: attribute 'reverse_range needs an array prefix, and generic type t has no class (LRM 6.5.3)
-- CHECK-NEXT: t.vhd:636..647: error[DT0330]: attribute 'ascending needs a scalar or array prefix, and generic type u has no class (LRM 6.5.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (type t);
  function f(x : t) return integer;
end package;
package body g is
  function f(x : t) return integer is
    variable s : string(1 to 3);
    variable n : integer;
  begin
    n := t'length;
    n := t'left;
    s := t'image(x);
    n := x'length;
    n := t'pos(x);
    n := x'pos(x);
    n := x'subtype'high;
    for k in t'range loop
      n := 1;
    end loop;
    for k in x'reverse_range loop
      n := 1;
    end loop;
    return n;
  end function;
end package body;
entity ge is
  generic (type u);
end entity;
architecture a of ge is
begin
  process
    variable b : boolean;
  begin
    b := u'ascending;
    wait;
  end process;
end architecture;
