-- Under --strict, a name of a deferred constant as the prefix of an
-- attribute name, or as an entity designator of an attribute specification,
-- before the end of its full declaration is the deviation DT0915 (LRM 4.8,
-- 7.2). The prefixes after the full declaration are not reported.
-- RUN: not downto bind --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:78..79: error[DT0915]: deferred constant b is the prefix of an attribute name before its full declaration, which LRM 4.8 does not admit
-- CHECK: t.vhd:103..104: error[DT0915]: deferred constant b is the prefix of an attribute name before its full declaration, which LRM 4.8 does not admit
-- CHECK: t.vhd:158..159: error[DT0915]: deferred constant b is named by an attribute specification before its full declaration, which LRM 4.8 does not admit
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant b : bit_vector(3 downto 0);
  constant n : integer := b'length;
  subtype s is b'subtype;
  attribute at : integer;
  attribute at of b : constant is 3;
end package;
package body p is
  constant b : bit_vector(3 downto 0) := "0000";
  constant m : integer := b'length + b'at;
end package body;
