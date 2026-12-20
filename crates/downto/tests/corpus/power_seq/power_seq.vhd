library ieee;
use ieee.std_logic_1164.all;
use work.pwr_pkg.all;

entity power_seq is
  generic (
    RAILS         : positive := 4;
    CLK_PERIOD    : time := 10 ns;
    RAMP_TIMES    : time_vector := (1 us, 500 ns, 2 us, 300 ns);
    PGOOD_TIMEOUT : time := 5 us
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    request  : in  std_ulogic;
    pgood    : in  std_ulogic_vector(RAILS - 1 downto 0);
    enable   : out std_ulogic_vector(RAILS - 1 downto 0);
    all_good : out std_ulogic;
    fault    : out std_ulogic
  );
end entity power_seq;

architecture rtl of power_seq is
  constant RAMPS : integer_vector(0 to RAILS - 1) :=
    ramp_cycles(RAMP_TIMES(RAMP_TIMES'left to RAMP_TIMES'left + RAILS - 1), CLK_PERIOD);
  constant TIMEOUT : natural := to_cycles(PGOOD_TIMEOUT, CLK_PERIOD);

  type phase_t is (S_OFF, S_RAMP, S_SETTLE, S_ON, S_DOWN, S_FAULT);

  shared variable log : event_log_t;

  signal phase  : phase_t := S_OFF;
  signal rail   : natural range 0 to RAILS - 1 := 0;
  signal timer  : natural range 0 to TIMEOUT := 0;
  signal en     : std_ulogic_vector(RAILS - 1 downto 0) := (others => '0');
  signal states : rail_state_vector(0 to RAILS - 1);
begin
  assert RAMP_TIMES'length >= RAILS
    report "RAMP_TIMES lists " & integer'image(RAMP_TIMES'length) & " rails" severity failure;
  assert RAMPS(RAILS - 1) < TIMEOUT report "timeout shorter than a ramp" severity failure;

  sequencer : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        phase <= S_OFF;
        rail  <= 0;
        timer <= 0;
        en    <= (others => '0');
      elsif brownout = '1' and phase /= S_OFF and phase /= S_FAULT then
        log.record_event(BROWNOUT_TRIP, rail);
        en    <= (others => '0');
        phase <= S_FAULT;
      else
        case phase is
          when S_OFF =>
            if request = '1' then
              en(0) <= '1';
              rail  <= 0;
              timer <= 0;
              phase <= S_RAMP;
            end if;
          when S_RAMP =>
            if timer >= RAMPS(rail) then
              timer <= 0;
              phase <= S_SETTLE;
            else
              timer <= timer + 1;
            end if;
          when S_SETTLE =>
            if pgood(rail) = '1' then
              timer <= 0;
              if rail = RAILS - 1 then
                log.record_event(POWER_UP, rail);
                phase <= S_ON;
              else
                rail <= rail + 1;
                en(rail + 1) <= '1';
                phase <= S_RAMP;
              end if;
            elsif timer = TIMEOUT then
              report sequencer'path_name & "rail " & integer'image(rail) & " timed out"
                severity note;
              log.record_event(RAIL_FAULT, rail);
              en    <= (others => '0');
              phase <= S_FAULT;
            else
              timer <= timer + 1;
            end if;
          when S_ON =>
            if pgood /= (pgood'range => '1') then
              log.record_event(RAIL_FAULT, RAILS - 1);
              en    <= (others => '0');
              phase <= S_FAULT;
            elsif request = '0' then
              phase <= S_DOWN;
            end if;
          when S_DOWN =>
            en(rail) <= '0';
            if rail = 0 then
              log.record_event(POWER_DOWN, 0);
              phase <= S_OFF;
            else
              rail <= rail - 1;
            end if;
          when S_FAULT =>
            if request = '0' then
              phase <= S_OFF;
            end if;
        end case;
      end if;
    end if;
  end process sequencer;

  rail_status : for i in 0 to RAILS - 1 generate
    states(i) <= GOOD when en(i) = '1' and pgood(i) = '1' else
                 RAMP when en(i) = '1' else
                 DISCHARGE when pgood(i) = '1' else
                 OFF;
  end generate rail_status;

  enable   <= en;
  all_good <= '1' when phase = S_ON else '0';
  fault    <= '1' when phase = S_FAULT else '0';
end architecture rtl;
