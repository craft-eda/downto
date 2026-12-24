-- A subtype that gives every index range at every level of nested arrays,
-- directly or by an index constraint on a subtype that left only the
-- outermost index range open, is fully constrained (LRM 5.1, 5.3.2.2,
-- 6.3), so it is a locally static subtype and its 'LENGTH is a locally
-- static choice (LRM 9.4.2 f, 10.9): three levels (k3), four levels (k4,
-- k4b) and an array of a record whose element is fully constrained (ak).
-- diag_static_nested_open_index_partially_constrained.vhd has the forms
-- that leave an inner index range open.
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.t(a) architecture t.vhd
-- CHECK:   subtype k3 : subtype local
-- CHECK:   subtype k4 : subtype local
-- CHECK:   subtype p4 : subtype none
-- CHECK:   subtype k4b : subtype local
-- CHECK:   type ak : subtype local
-- CHECK:   576..585 k3'length : local
-- CHECK:   606..615 k4'length : local
-- CHECK:   641..651 k4b'length : local
-- CHECK:   677..686 ak'length : local
-- CHECK-NOT: error
-- FILE: t.vhd
entity t is end;
architecture a of t is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  type u4 is array (natural range <>) of u3;
  subtype k3 is u3(0 to 1)(0 to 2)(3 downto 0);
  subtype k4 is u4(0 to 1)(0 to 1)(0 to 2)(3 downto 0);
  subtype p4 is u4(open)(0 to 1)(0 to 2)(3 downto 0);
  subtype k4b is p4(0 to 3);
  type rr is record f : u3; end record;
  subtype rk is rr(f(0 to 1)(0 to 2)(3 downto 0));
  type ak is array (0 to 1) of rk;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when k3'length => null;
      when k4'length + 10 => null;
      when k4b'length + 20 => null;
      when ak'length + 30 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
