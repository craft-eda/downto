-- A pure function may reference constants, its own parameters and
-- declarations, call pure functions, and take an attribute of a signal
-- declared outside it, which NVC 1.23.1 and GHDL 6.1.0 accept; an impure
-- function may read an outer signal (LRM 4.3).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  constant k : integer := 3;
  signal s : bit_vector(3 downto 0);
  function helper (x : integer) return integer is begin return x + k; end function;
  function f (signal p : in bit; x : integer) return integer is
    variable acc : integer := 0;
  begin
    for i in 0 to x loop
      acc := acc + helper(i);
    end loop;
    if p = '1' then
      return acc + s'length;
    end if;
    return acc;
  end function;
  impure function g return bit is begin return s(0); end function;
begin
end;
