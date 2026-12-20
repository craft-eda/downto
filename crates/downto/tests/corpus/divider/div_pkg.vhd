library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package div_pkg is
  type div_result is record
    quotient  : signed;
    remainder : signed;
    by_zero   : boolean;
  end record div_result;

  function restoring_divide(n, d : unsigned) return unsigned;
  function signed_divide(n, d : signed) return div_result;
  function leading_zeros(v : unsigned) return natural;
end package div_pkg;

package body div_pkg is
  -- Bit-serial restoring division; returns quotient & remainder.
  function restoring_divide(n, d : unsigned) return unsigned is
    constant W : positive := n'length;
    variable q : unsigned(W - 1 downto 0) := n;
    variable r : unsigned(W downto 0) := (others => '0');
    variable trial : unsigned(W downto 0);
  begin
    for i in W - 1 downto 0 loop
      r := r(W - 1 downto 0) & q(W - 1);
      q := shift_left(q, 1);
      trial := r - resize(d, W + 1);
      if trial(W) = '0' then
        r := trial;
        q(0) := '1';
      end if;
    end loop;
    return q & r(W - 1 downto 0);
  end function restoring_divide;

  function signed_divide(n, d : signed) return div_result is
    constant W : positive := n'length;
    variable result : div_result(quotient(W - 1 downto 0), remainder(W - 1 downto 0));
    variable qr : unsigned(2 * W - 1 downto 0);
  begin
    if d = 0 then
      result := (quotient => (others => '1'), remainder => n, by_zero => true);
      return result;
    end if;
    qr := restoring_divide(unsigned(abs n), unsigned(abs d));
    result.quotient  := signed(qr(2 * W - 1 downto W));
    result.remainder := signed(qr(W - 1 downto 0));
    if (n(n'left) xor d(d'left)) = '1' then
      result.quotient := -result.quotient;
    end if;
    if n(n'left) = '1' then
      result.remainder := -result.remainder;
    end if;
    result.by_zero := false;
    return result;
  end function signed_divide;

  function leading_zeros(v : unsigned) return natural is
    variable count : natural := 0;
  begin
    scan : for i in v'range loop
      exit scan when v(i) = '1';
      count := count + 1;
    end loop scan;
    return count;
  end function leading_zeros;
end package body div_pkg;
