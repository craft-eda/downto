library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std_unsigned.all;
use ieee.numeric_std.std_match;
use work.irq_pkg.all;

entity irq_ctrl is
  generic (
    SOURCES     : positive range 2 to MAX_SOURCES := 8;
    VECTOR_BASE : natural := 16#40#;
    MIN_SPACING : time := 20 ns
  );
  port (
    clk     : in     std_ulogic;
    rst     : in     std_ulogic;
    irq_in  : in     std_ulogic_vector(SOURCES - 1 downto 0);
    mask_we : in     std_ulogic;
    mask_wd : in     std_ulogic_vector(SOURCES - 1 downto 0);
    ack     : in     std_ulogic;
    pending : buffer std_ulogic_vector(SOURCES - 1 downto 0);
    irq_out : buffer std_ulogic;
    vector  : out    std_ulogic_vector(7 downto 0);
    status  : out    std_ulogic_vector(1 downto 0);
    storm   : out    std_ulogic;
    wake    : out    std_ulogic;
    -- Reference node of the analog comparator bank; routed, never driven.
    vref    : linkage bit
  );
begin
  ack_only_when_requested : process (ack) is
  begin
    if ack'active and ack = '1' then
      assert irq_out = '1' report "acknowledge without request" severity warning;
    end if;
  end process ack_only_when_requested;

  postponed assert rst = '1' or not is_x(irq_in)
    report "irq_in carries metavalues" severity warning;
end entity irq_ctrl;

architecture rtl of irq_ctrl is
  constant IDX_W : natural := clog2(SOURCES);
  constant NONE        : std_ulogic_vector(SOURCES - 1 downto 0) := (others => '0');
  constant ALL_SOURCES : std_ulogic_vector(SOURCES - 1 downto 0) := (others => '1');
  constant WAKE_PATTERN : std_ulogic_vector(SOURCES - 1 downto 0) := (0 => '1', others => '-');

  signal state      : irq_state_t := IDLE;
  signal mask       : std_ulogic_vector(SOURCES - 1 downto 0);
  signal latched    : std_ulogic_vector(SOURCES - 1 downto 0);
  signal active_idx : std_ulogic_vector(IDX_W - 1 downto 0);
  signal more_pending : std_ulogic;
  signal serving      : std_ulogic_vector(1 downto 0);
begin
  capture : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        latched <= (others => '0');
        mask    <= (others => '1');
      else
        mask <= mask_wd when mask_we = '1' else unaffected;
        for i in latched'range loop
          if irq_in(i) = '1' then
            latched(i) <= '1';
          elsif state = RETIRE and to_integer(active_idx) = i then
            latched(i) <= '0';
          end if;
        end loop;
      end if;
    end if;
  end process capture;

  pending <= latched and mask;

  fsm : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state      <= IDLE;
        active_idx <= (others => '0');
      else
        case state is
          when IDLE =>
            if pending /= NONE then
              assert (pending and not (ALL_SOURCES sll first_set(pending))) = NONE
                report "priority encoder skipped a source" severity error;
              active_idx <= encode(pending, IDX_W);
              state      <= SERVICE;
            end if;
          when SERVICE =>
            with ack select state <= RETIRE when '1', unaffected when others;
          when RETIRE =>
            state <= IDLE;
        end case;
      end if;
    end if;
  end process fsm;

  irq_out <= '1' when state = SERVICE else '0';

  vector <= to_slv(VECTOR_BASE + to_integer(active_idx), vector'length) when irq_out = '1'
            else unaffected;

  -- Another source is still waiting behind the one being serviced.
  more_pending <= '1' when (pending srl (to_integer(active_idx) + 1)) /= NONE else '0';
  serving <= "11" when more_pending = '1' else "01";

  with state select
    status <= serving when SERVICE,
              "10" when RETIRE,
              unaffected when others;

  storm_detect : process (clk) is
  begin
    if rising_edge(clk) then
      storm <= '1' when irq_in'last_active < MIN_SPACING and rst = '0' else '0';
    end if;
  end process storm_detect;

  wake <= '1' when std_match(irq_in, WAKE_PATTERN) else '0';
end architecture rtl;
