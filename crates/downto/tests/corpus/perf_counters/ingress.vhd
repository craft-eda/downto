library ieee;
use ieee.std_logic_1164.all;

-- Per-port admission limiter in front of the statistics counters.
entity rate_limiter is
  generic (BURST : positive := 8; REFILL : positive := 4);
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    frame : in  std_ulogic;
    allow : out std_ulogic
  );
end entity rate_limiter;

architecture token_bucket of rate_limiter is
  signal tokens : natural range 0 to BURST := BURST;
  signal tick   : natural range 0 to REFILL - 1 := 0;
begin
  bucket : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        tokens <= BURST;
        tick   <= 0;
      else
        tick <= (tick + 1) mod REFILL;
        if frame = '1' and tokens > 0 then
          tokens <= tokens - 1;
        elsif tick = REFILL - 1 and tokens < BURST then
          tokens <= tokens + 1;
        end if;
      end if;
    end if;
  end process bucket;
  allow <= '1' when tokens > 0 else '0';
end architecture token_bucket;

architecture passthrough of rate_limiter is
begin
  allow <= '1';
end architecture passthrough;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.perf_pkg.all;

-- Multi-port ingress stage: each port accepts length-tagged frames into a
-- small credit pool and drops frames that exceed the remaining credit.
entity ingress is
  generic (
    PORTS   : positive := 3;
    CREDITS : positive := 64;
    LIMITER : limiter_kind_t := UNLIMITED
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    valid     : in  std_ulogic_vector(PORTS - 1 downto 0);
    length    : in  unsigned(7 downto 0);
    drain     : in  std_ulogic;
    accepted  : out std_ulogic_vector(PORTS - 1 downto 0);
    throttled : out std_ulogic_vector(PORTS - 1 downto 0)
  );
end entity ingress;

architecture rtl of ingress is
  component limiter_c is
    generic (BURST : positive := 8; REFILL : positive := 4);
    port (clk, rst, frame : in std_ulogic; allow : out std_ulogic);
  end component limiter_c;
begin
  port_gen : for p in 0 to PORTS - 1 generate
    shared variable stats : stats_t;
    signal credit : natural range 0 to CREDITS := CREDITS;
    signal allow  : std_ulogic;
  begin
    limit : case LIMITER generate
      when bucket_alt : BUCKET =>
        for lim : limiter_c use entity work.rate_limiter(token_bucket);
      begin
        lim : component limiter_c port map (clk => clk, rst => rst, frame => valid(p), allow => allow);
      when open_alt : UNLIMITED =>
        lim : component limiter_c port map (clk => clk, rst => rst, frame => valid(p), allow => allow);
    end generate limit;
    throttled(p) <= not allow;

    pool : process (clk) is
      variable need : natural;
    begin
      if rising_edge(clk) then
        accepted(p) <= '0';
        if rst = '1' then
          credit <= CREDITS;
          stats.reset;
        elsif valid(p) = '1' then
          need := to_integer(length);
          if need <= credit then
            credit <= credit - need;
            accepted(p) <= '1';
            stats.add(FRAMES_IN);
            stats.add(BYTES_IN, need);
          else
            stats.add(FRAMES_DROPPED);
          end if;
        elsif drain = '1' then
          credit <= CREDITS;
        elsif credit = 0 then
          stats.add(STALL_CYCLES);
        end if;
      end if;
    end process pool;
  end generate port_gen;
end architecture rtl;
