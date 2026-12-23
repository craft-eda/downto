-- By default a deferred constant may prefix an attribute name or be
-- decorated by an attribute specification before its full declaration, as
-- NVC 1.23.1 and GHDL 6.1.0 accept; under --strict it is DT0916 (LRM 4.8).
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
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
