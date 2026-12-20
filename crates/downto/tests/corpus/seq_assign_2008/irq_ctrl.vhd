library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.irq_pkg.all;

entity irq_ctrl is
  generic (
    N_SOURCES  : positive := 8;
    TRIGGERS : trigger_vector := (0 to 7 => level_high);
    TIMER_BITS : positive := 16
  );
  port (
    clk       : in  std_ulogic;
    rst_n     : in  std_ulogic;
    sources   : in  std_ulogic_vector(N_SOURCES - 1 downto 0);
    mask_we   : in  std_ulogic;
    mask_in   : in  std_ulogic_vector(N_SOURCES - 1 downto 0);
    ack       : in  std_ulogic;
    reload    : in  unsigned(TIMER_BITS - 1 downto 0);
    mode      : in  std_ulogic_vector(1 downto 0);
    irq       : out std_ulogic;
    irq_index : out unsigned(index_bits(N_SOURCES + 1) - 1 downto 0);
    grant     : out std_ulogic_vector(N_SOURCES downto 0)
  );
end entity irq_ctrl;

architecture rtl of irq_ctrl is
  alias trig : trigger_vector(0 to TRIGGERS'length - 1) is TRIGGERS;
  constant TIMER_SOURCE : natural := N_SOURCES;
  signal mask       : std_ulogic_vector(N_SOURCES - 1 downto 0);
  signal prev       : std_ulogic_vector(N_SOURCES - 1 downto 0);
  signal pending    : std_ulogic_vector(N_SOURCES downto 0);
  signal count      : unsigned(TIMER_BITS - 1 downto 0) := (others => '0');
  signal expired    : std_ulogic;
  signal found      : std_ulogic;
  signal first      : unsigned(irq_index'range);
  signal timer_mode : string(1 to 6);
begin
  assert TRIGGERS'length = N_SOURCES
    report "one trigger kind per source required" severity failure;

  find_first(pending, first, found);

  check_onehot(grant, "grant");

  postponed assert not (found = '1' and pending = (pending'range => '0'))
    report "found without pending" severity error;

  with mode select
    timer_mode <= "off   " when "00",
                  "single" when "01",
                  "repeat" when "10",
                  "count " when others;

  timer : process (clk) is
    variable next_count : unsigned(count'range);
  begin
    if rising_edge(clk) then
      with mode select? next_count :=
        count when "00",
        count - 1 when "-1",
        reload when others;
      if count = 0 then
        next_count := reload when mode = "10" else count;
      end if;
      expired <= '1' when count = 1 and mode /= "00" else '0';
      count <= (others => '0') when rst_n = '0' else next_count;
    end if;
  end process timer;

  capture : process (clk) is
    variable hit : std_ulogic;
  begin
    if rising_edge(clk) then
      if rst_n = '0' then
        mask <= (others => '0');
        pending <= (others => '0');
        prev <= (others => '0');
      else
        prev <= sources;
        if mask_we = '1' then
          mask <= mask_in;
        end if;
        for i in 0 to N_SOURCES - 1 loop
          case trig(i) is
            when level_high => hit := sources(i);
            when level_low  => hit := not sources(i);
            when edge_rise  => hit := sources(i) and not prev(i);
            when edge_fall  => hit := prev(i) and not sources(i);
          end case;
          pending(i) <= '0' when ack = '1' and first = i else
                        '1' when (hit and mask(i)) = '1' else
                        pending(i);
        end loop;
        pending(TIMER_SOURCE) <= '0' when ack = '1' and first = TIMER_SOURCE else
                                 pending(TIMER_SOURCE) or expired;
      end if;
    end if;
  end process capture;

  outputs : process (all) is
  begin
    irq <= found;
    irq_index <= first;
    grant <= (others => '0');
    if found then
      grant(to_integer(first)) <= '1';
    end if;
  end process outputs;

  watchdog : postponed process (clk) is
  begin
    if rising_edge(clk) and count > reload then
      report "timer above reload value in mode " & timer_mode severity warning;
    end if;
  end process watchdog;
end architecture rtl;
