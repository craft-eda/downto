-- Random reads and writes with locality against a flat reference memory.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.uniform;
use work.cache_pkg.all;

entity cache_2way_tb is
  generic (
    SETS       : positive := 4;
    LINE_WORDS : positive := 4;
    LATENCY    : natural  := 2;
    ACCESSES   : positive := 400
  );
end entity cache_2way_tb;

architecture sim of cache_2way_tb is
  constant ADDR_BITS : positive := 10;

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal cpu_req  : std_ulogic := '0';
  signal cpu_we   : std_ulogic := '0';
  signal cpu_addr : unsigned(ADDR_BITS - 1 downto 0) := (others => '0');
  signal cpu_wdat : word_t := (others => '0');
  signal cpu_rdat : word_t;
  signal cpu_ack  : std_ulogic;
  signal mem_req  : std_ulogic;
  signal mem_we   : std_ulogic;
  signal mem_line : natural;
  signal mem_wdat : line_t(0 to LINE_WORDS - 1);
  signal mem_rdat : line_t(0 to LINE_WORDS - 1);
  signal mem_ack  : std_ulogic;
  signal stats    : cache_stats_t;
  signal accesses_seen : natural;
  signal done     : boolean := false;
begin
  clk <= not clk after 5 ns when not done else '0';

  dut : entity work.cache_2way
    generic map (ADDR_BITS => ADDR_BITS, SETS => SETS, LINE_WORDS => LINE_WORDS)
    port map (
      clk => clk, rst => rst,
      cpu_req => cpu_req, cpu_we => cpu_we, cpu_addr => cpu_addr, cpu_wdat => cpu_wdat,
      cpu_rdat => cpu_rdat, cpu_ack => cpu_ack,
      mem_req => mem_req, mem_we => mem_we, mem_line => mem_line, mem_wdat => mem_wdat,
      mem_rdat => mem_rdat, mem_ack => mem_ack, stats => stats);

  memory : entity work.line_memory
    generic map (ADDR_BITS => ADDR_BITS, LINE_WORDS => LINE_WORDS, LATENCY => LATENCY)
    port map (clk => clk, mem_req => mem_req, mem_we => mem_we, mem_line => mem_line,
              mem_wdat => mem_wdat, mem_rdat => mem_rdat, mem_ack => mem_ack,
              accesses => accesses_seen);

  stimulus : process is
    type ref_t is array (0 to 2 ** ADDR_BITS - 1) of word_t;
    variable ref    : ref_t;
    variable seed1  : positive := 17;
    variable seed2  : positive := 4242;
    variable r      : real;
    variable a      : natural;
    variable region : natural := 0;
    variable reads  : natural := 0;

    impure function rand(bound : positive) return natural is
    begin
      uniform(seed1, seed2, r);
      return integer(r * real(bound - 1));
    end function rand;
  begin
    for i in ref'range loop
      ref(i) := init_word(i);
    end loop;
    wait for 22 ns;
    rst <= '0';
    wait until rising_edge(clk);

    for n in 1 to ACCESSES loop
      -- Move the hot region now and then so that sets conflict.
      if rand(16) = 0 then
        region := rand(2 ** ADDR_BITS / 64) * 64;
      end if;
      a := (region + rand(3 * SETS * LINE_WORDS)) mod 2 ** ADDR_BITS;
      cpu_addr <= to_unsigned(a, ADDR_BITS);
      cpu_req  <= '1';
      if rand(3) = 0 then
        cpu_we   <= '1';
        cpu_wdat <= std_ulogic_vector(to_unsigned(n * 7919 mod 65536, 16)) & x"C0DE";
        ref(a)   := std_ulogic_vector(to_unsigned(n * 7919 mod 65536, 16)) & x"C0DE";
      else
        cpu_we <= '0';
      end if;
      wait until rising_edge(clk);
      cpu_req <= '0';
      wait until rising_edge(clk) and cpu_ack = '1';
      if cpu_we = '0' then
        reads := reads + 1;
        assert cpu_rdat = ref(a)
          report "read mismatch at " & integer'image(a) severity failure;
      end if;
    end loop;

    wait until rising_edge(clk);
    report "hits " & integer'image(stats.hits) & " misses " & integer'image(stats.misses)
      & " writebacks " & integer'image(stats.writebacks)
      & " memory accesses " & integer'image(accesses_seen);
    assert stats.hits + stats.misses - stats.refills = ACCESSES
      report "every access ends in exactly one hit" severity failure;
    assert stats.misses = stats.refills severity failure;
    assert accesses_seen = stats.refills + stats.writebacks severity failure;
    assert stats.hits > 0 and stats.misses > 0 and stats.writebacks > 0
      report "stimulus did not exercise hits, misses and write-backs" severity failure;
    assert reads > 0 severity failure;
    report "cache_2way: PASS";
    done <= true;
    -- Let the clock settle after it stops.
    wait for 10 ns;
    std.env.finish;
  end process stimulus;
end architecture sim;
