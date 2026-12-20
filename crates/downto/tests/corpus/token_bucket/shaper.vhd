-- Packet-length queue in front of a token bucket.
library ieee;
use ieee.std_logic_1164.all;
use work.shaper_pkg.all;

entity shaper is
  generic (
    RATE       : bit_rate   := 100 mbps;
    BURST      : byte_count := 2 kib;
    CLK_PERIOD : time       := 10 ns;
    DEPTH      : positive   := 16);
  port (
    clk, rst   : in  std_ulogic;
    in_valid   : in  std_ulogic;
    in_len     : in  natural;
    sent_valid : out std_ulogic;
    sent_len   : out natural;
    drops      : out natural;
    backlog    : out natural;
    level      : out natural);
end entity shaper;

architecture rtl of shaper is
  type length_ring_t is array (0 to DEPTH - 1) of natural;

  signal ring       : length_ring_t := (others => 0);
  signal rd, wr     : natural range 0 to DEPTH - 1 := 0;
  signal count      : natural range 0 to DEPTH := 0;
  signal dropped    : natural := 0;
  signal head_valid : std_ulogic;
  signal head_len   : natural;
  signal depart     : std_ulogic;
begin
  head_valid <= '1' when count > 0 else '0';
  head_len   <= ring(rd);

  queue : process (clk) is
    variable n : natural range 0 to DEPTH;
  begin
    if rising_edge(clk) then
      sent_valid <= '0';
      if rst = '1' then
        rd      <= 0;
        wr      <= 0;
        count   <= 0;
        dropped <= 0;
      else
        n := count;
        if depart = '1' then
          sent_valid <= '1';
          sent_len   <= ring(rd);
          rd         <= (rd + 1) mod DEPTH;
          n          := n - 1;
        end if;
        if in_valid = '1' then
          if n < DEPTH then
            ring(wr) <= in_len;
            wr       <= (wr + 1) mod DEPTH;
            n        := n + 1;
          else
            dropped <= dropped + 1;
          end if;
        end if;
        count <= n;
      end if;
    end if;
  end process queue;

  bucket : entity work.token_bucket
    generic map (RATE => RATE, BURST => BURST, CLK_PERIOD => CLK_PERIOD)
    port map (
      clk => clk, rst => rst, head_valid => head_valid, head_len => head_len,
      depart => depart, level => level);

  drops   <= dropped;
  backlog <= count;
end architecture rtl;
