-- A deferred constant of a library package has, during elaboration, the
-- value of its full declaration in the package body, which is elaborated
-- before any block that uses the package (LRM 4.8, 14.2): in a constant, a
-- function of the body and a subtype.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant r : integer = 4
-- CHECK-NEXT:   constant rf : integer = 5
-- CHECK-NEXT:   signal s : bit_vector(3 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant k : integer;
  function f return integer;
end package;
package body p is
  constant k : integer := 4;
  function f return integer is
  begin
    return k + 1;
  end function;
end package body;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  constant r : integer := k;
  constant rf : integer := f;
  signal s : bit_vector(k - 1 downto 0);
begin
end architecture;
