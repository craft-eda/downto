library ieee;
use ieee.std_logic_1164.all;

entity stream_reg is
  generic (WIDTH : positive := 32);
  port (
    clk     : in  std_ulogic;
    s_valid : in  std_ulogic;
    s_ready : out std_ulogic;
    s_data  : in  std_ulogic_vector(WIDTH - 1 downto 0);
    m_valid : out std_ulogic;
    m_ready : in  std_ulogic;
    m_data  : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity stream_reg;

architecture rtl of stream_reg is
  signal valid : std_ulogic := '0';
  signal data  : std_ulogic_vector(WIDTH - 1 downto 0);
  signal valid : std_ulogic := '0';
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if valid = '0' or m_ready = '1' then
        valid <= s_valid;
        data  <= s_data;
      end if;
    end if;
  end process;
  s_ready <= not valid or m_ready;
  m_valid <= valid;
  m_data  <= data;
end architecture rtl;
