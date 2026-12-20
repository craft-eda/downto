library ieee;
use ieee.std_logic_1164.all;

entity trace_buffer is
  generic (DEPTH : positive := 32);
  port (
    clk   : in  std_ulogic;
    valid : in  std_ulogic;
    count : out natural
  );
end entity trace_buffer;

architecture sim of trace_buffer is
  type sample_t is array (natural range <>) of std_ulogic_vector(7 downto 0);
  type sample_ptr is access sample_t;
begin
  capture : block is
    shared variable store : sample_ptr;
    signal seen : natural := 0;
  begin
    process (clk) is
    begin
      if rising_edge(clk) and valid = '1' and seen < DEPTH then
        seen <= seen + 1;
      end if;
    end process;
    count <= seen;
  end block capture;
end architecture sim;
