library ieee;
use ieee.std_logic_1164.all;

entity run_length is
  port (
    clk    : in  std_ulogic;
    sample : in  std_ulogic_vector(7 downto 0);
    run    : out natural
  );
end entity run_length;

architecture rtl of run_length is
begin
  count : process (clk) is
    variable last   : std_ulogic_vector(7 downto 0) := (others => '0');
    variable length : natural := 0;

    function repeats(v, prev : std_ulogic_vector) return boolean is
    begin
      return v = last;
    end function;
  begin
    if rising_edge(clk) then
      if repeats(sample, last) then
        length := length + 1;
      else
        length := 1;
      end if;
      last := sample;
      run  <= length;
    end if;
  end process count;
end architecture rtl;
