library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package gray_generic_pkg is
  generic (WIDTH : positive);

  subtype code_t is std_ulogic_vector(WIDTH - 1 downto 0);
  constant ZERO : code_t := (others => '0');
  constant LAST : code_t := '1' & (WIDTH - 2 downto 0 => '0');

  function to_gray(b : unsigned(WIDTH - 1 downto 0)) return code_t;
  function to_binary(g : code_t) return unsigned;
  function increment(g : code_t) return code_t;
  function distance(a, b : code_t) return natural;
end package gray_generic_pkg;

package body gray_generic_pkg is
  function to_gray(b : unsigned(WIDTH - 1 downto 0)) return code_t is
  begin
    return std_ulogic_vector(b xor shift_right(b, 1));
  end function to_gray;

  function to_binary(g : code_t) return unsigned is
    variable b : unsigned(WIDTH - 1 downto 0);
  begin
    b(WIDTH - 1) := g(WIDTH - 1);
    for i in WIDTH - 2 downto 0 loop
      b(i) := b(i + 1) xor g(i);
    end loop;
    return b;
  end function to_binary;

  function increment(g : code_t) return code_t is
  begin
    return to_gray(to_binary(g) + 1);
  end function increment;

  function distance(a, b : code_t) return natural is
    variable count : natural := 0;
  begin
    for i in code_t'range loop
      if a(i) /= b(i) then
        count := count + 1;
      end if;
    end loop;
    return count;
  end function distance;
end package body gray_generic_pkg;

package gray4_pkg is new work.gray_generic_pkg generic map (WIDTH => 4);
package gray12_pkg is new work.gray_generic_pkg generic map (WIDTH => 12);
