-- Token bucket: earns tokens every clock up to the burst size and releases
-- the packet at the head of the queue once enough tokens are available.
library ieee;
use ieee.std_logic_1164.all;
use work.shaper_pkg.all;

entity token_bucket is
  generic (
    RATE       : bit_rate   := 100 mbps;
    BURST      : byte_count := 2 kib;
    CLK_PERIOD : time       := 10 ns);
  port (
    clk, rst   : in  std_ulogic;
    head_valid : in  std_ulogic;
    head_len   : in  natural;
    depart     : out std_ulogic;
    level      : out natural);
end entity token_bucket;

architecture rtl of token_bucket is
  constant INC : tokens_t := increment(RATE, CLK_PERIOD);
  constant CAP : tokens_t := to_tokens(BURST);

  signal tokens   : tokens_t   := CAP;
  signal departed : std_ulogic := '0';
begin
  assert INC > 0
    report "token_bucket: rate " & bit_rate'image(RATE) & " earns no token per "
           & time'image(CLK_PERIOD)
    severity failure;

  earn_and_spend : process (clk) is
    variable t    : tokens_t;
    variable cost : tokens_t;
  begin
    if rising_edge(clk) then
      departed <= '0';
      if rst then
        tokens <= CAP;
      else
        t := tokens + INC;
        if t > CAP then
          t := CAP;
        end if;
        -- The queue pops on the edge after a departure; skip that cycle.
        if head_valid and not departed then
          cost := head_len * 2 ** FRAC;
          assert cost <= CAP
            report "packet of " & natural'image(head_len) & " bytes exceeds the burst"
            severity failure;
          if t >= cost then
            t        := t - cost;
            departed <= '1';
          end if;
        end if;
        tokens <= t;
      end if;
    end if;
  end process earn_and_spend;

  depart <= departed;
  level  <= whole_bytes(tokens);
end architecture rtl;
