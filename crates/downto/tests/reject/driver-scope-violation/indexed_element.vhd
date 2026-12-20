library ieee;
use ieee.std_logic_1164.all;

entity credit_flags is
  generic (VCS : positive := 4);
  port (
    clk    : in  std_ulogic;
    empty  : in  std_ulogic_vector(VCS - 1 downto 0);
    starve : out std_ulogic_vector(VCS - 1 downto 0)
  );
end entity credit_flags;

architecture rtl of credit_flags is
  signal flags : std_ulogic_vector(VCS - 1 downto 0) := (others => '0');

  procedure mark(signal v : inout std_ulogic_vector; idx : natural) is
  begin
    flags(idx) <= '1';
  end procedure;
begin
  scan : process (clk) is
  begin
    if rising_edge(clk) then
      for i in 0 to VCS - 1 loop
        if empty(i) = '1' then
          mark(flags, i);
        end if;
      end loop;
    end if;
  end process scan;
  starve <= flags;
end architecture rtl;
