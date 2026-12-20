library ieee;
use ieee.std_logic_1164.all;

entity spi_sampler is
  generic (BITS : positive := 16);
  port (
    sclk : in  std_ulogic;
    cs_n : in  std_ulogic;
    sdi  : in  std_ulogic;
    word : out std_ulogic_vector(BITS - 1 downto 0)
  );
end entity spi_sampler;

architecture behav of spi_sampler is
begin
  shift_in : process is
    variable shreg : std_ulogic_vector(BITS - 1 downto 0);

    impure function next_bit return boolean is
    begin
      wait until rising_edge(sclk);
      return sdi = '1';
    end function;
  begin
    wait until cs_n = '0';
    for i in BITS - 1 downto 0 loop
      wait until rising_edge(sclk);
      shreg(i) := '1' when next_bit else '0';
    end loop;
    word <= shreg;
  end process shift_in;
end architecture behav;
