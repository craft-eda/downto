-- A generic type of a block statement, or of a package or subprogram whose
-- header has a generic map, denotes the subtype given as its actual (LRM
-- 6.5.3), so the attributes of that subtype apply to it and to its
-- objects. Typing does not substitute the actual there yet and reports
-- nothing. NVC 1.23.1 rejects the block and the package; GHDL 6.1.0
-- rejects the block and stops with an internal error on the package;
-- neither parses a generic map in a subprogram header.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gt entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity gt is
end entity;
architecture a of gt is
  package lp is
    generic (type t);
    generic map (t => bit_vector(0 to 3));
    constant n : integer := t'length;
  end package;
  function f generic (type t) generic map (t => bit_vector(0 to 3))
    parameter (x : t) return integer is
  begin
    return x'length + t'left;
  end function;
begin
  b : block is
    generic (type t);
    generic map (t => bit_vector(0 to 3));
    constant n : integer := t'length;
    signal s : t;
  begin
    process is
      variable m : integer;
    begin
      for k in t'range loop
        m := k;
      end loop;
      for k in s'reverse_range loop
        m := k;
      end loop;
      wait;
    end process;
  end block;
end architecture;
