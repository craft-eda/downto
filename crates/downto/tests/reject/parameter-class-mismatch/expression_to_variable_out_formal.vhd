library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package mem_model is
  type word_array is array (natural range <>) of std_ulogic_vector(31 downto 0);
  procedure read_word(addr : natural; variable data : out std_ulogic_vector(31 downto 0));
  procedure checksum(base, count : natural; variable sum : out unsigned(31 downto 0));
end package mem_model;

package body mem_model is
  procedure read_word(addr : natural; variable data : out std_ulogic_vector(31 downto 0)) is
  begin
    data := std_ulogic_vector(to_unsigned(addr * 4, 32));
  end procedure;

  procedure checksum(base, count : natural; variable sum : out unsigned(31 downto 0)) is
    variable acc   : unsigned(31 downto 0) := (others => '0');
    variable value : std_ulogic_vector(31 downto 0);
  begin
    for addr in base to base + count - 1 loop
      read_word(addr, value(31 downto 16) & value(15 downto 0));
      acc := acc + unsigned(value);
    end loop;
    sum := acc;
  end procedure;
end package body mem_model;
