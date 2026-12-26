-- A bound that is an element of the record a function returns gives the index
-- of an array type and the parameter of a loop their type (LRM 5.3.2.2, 8.3,
-- 10.10): s takes no BOOLEAN index, and b no INTEGER.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: : error[DT0315]: no visible name s accepts boolean
-- CHECK-NEXT: : error[DT0302]: expression of type integer where type bit is required
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type geometry is record lines : natural; end record;
  function geo return geometry is begin return (lines => 4); end function;
  type t is array (0 to geo.lines - 1) of bit;
  signal s : t;
  signal b, c : bit;
begin
  b <= s(1);
  c <= s(true);
  process
    variable b : bit;
    variable n : integer;
  begin
    for i in 0 to geo.lines - 1 loop n := i; end loop;
    for i in 0 to geo.lines - 1 loop b := i; end loop;
    wait;
  end process;
end architecture;
