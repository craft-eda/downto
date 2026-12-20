library ieee;
use ieee.std_logic_1164.all;
use work.backplane_pkg.all;

entity backplane is
  generic (
    MASTERS : positive := 3;
    T_ON    : time := 2 ns;
    T_OFF   : time := 1 ns;
    T_PROP  : time := 4 ns
  );
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    req     : in  std_ulogic_vector(0 to MASTERS - 1);
    wdata   : in  word_array(0 to MASTERS - 1);
    addr    : in  std_ulogic_vector(3 downto 0);
    grant   : out std_ulogic_vector(0 to MASTERS - 1);
    rdata   : out std_ulogic_vector(7 downto 0);
    owner   : out integer;
    target  : out std_ulogic_vector(3 downto 0);
    phase   : out bus_phase_t;
    aborted : out std_ulogic
  );
end entity backplane;

architecture rtl of backplane is
  signal grant_i   : std_ulogic_vector(0 to MASTERS - 1) := (others => '0');
  signal last_owner : owner_t register := -1;
  signal line_data : std_ulogic_vector(7 downto 0);
  signal phase_i   : bus_phase_t := IDLE;
  signal requests  : natural := 0;
  signal req_late  : std_ulogic_vector(0 to MASTERS - 1);
begin
  arbiter : process (clk) is
    variable winner : integer;
  begin
    if rising_edge(clk) then
      if rst = '1' or bus_error = '1' then
        grant_i <= (others => '0');
        phase_i <= IDLE;
      else
        case phase_i is
          when IDLE =>
            winner := -1;
            for m in MASTERS - 1 downto 0 loop
              if ?? req(m) then
                winner := m;
              end if;
            end loop;
            if winner >= 0 then
              grant_i <= (others => '0');
              grant_i(winner) <= '1';
              phase_i <= next_phase(phase_i);
            end if;
          when TURNAROUND =>
            assert bus_phase_t'leftof(phase_i) = DATA severity failure;
            assert grant_i'driving report "arbiter lost its grant driver" severity failure;
            if grant_i'driving_value /= (grant_i'range => '0') then
              grant_i <= (others => '0');
            end if;
            phase_i <= next_phase(phase_i);
          when others =>
            phase_i <= next_phase(phase_i);
        end case;
      end if;
    end if;
  end process arbiter;

  lanes : for b in line_data'range generate
    signal line : std_logic bus;
    disconnect line : std_logic after T_OFF;
  begin
    drivers : for m in 0 to MASTERS - 1 generate
      drive : block (grant_i(m) = '1' and phase_i = DATA) is
      begin
        line <= guarded wdata(m)(b) after T_ON;
      end block drive;
    end generate drivers;
    line_data(b) <= to_x01(line);
  end generate lanes;

  ownership : for m in 0 to MASTERS - 1 generate
    track : block (grant_i(m) = '1') is
    begin
      last_owner <= guarded m;
    end block track;
  end generate ownership;

  with addr select?
    target <= "0001" when "00--",
              "0010" when "01--",
              "0100" when "10-0",
              "1000" when "1--1",
              "0000" when others;

  count_requests : process (req'transaction) is
  begin
    if req'event and req /= (req'range => '0') then
      requests <= requests + 1;
    end if;
  end process count_requests;

  req_late <= req'delayed(T_PROP);

  rdata   <= transport line_data after T_PROP;
  grant   <= reject T_ON / 2 inertial grant_i after T_ON;
  owner   <= last_owner;
  phase   <= phase_i;
  aborted <= '1' when bus_error = '1' and req_late /= (req_late'range => '0') else '0';

  contention : postponed process (line_data) is
  begin
    if line_data'quiet(T_ON) then
      assert not is_x(line_data) or phase_i /= DATA
        report contention'instance_name & ": bus contention" severity warning;
    end if;
  end process contention;
end architecture rtl;
