-- Single-port SDRAM controller with an open-row policy and periodic
-- refresh. All timing limits are derived from TIMING and CLK_PERIOD at
-- elaboration time.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library sdram_lib;
use sdram_lib.sdram_pkg.all;

entity sdram_ctrl is
  generic (
    CLK_PERIOD : time           := 10 ns;
    TIMING     : sdram_timing_t := DEFAULT_TIMING;
    ROW_BITS   : positive       := 4;
    COL_BITS   : positive       := 4
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    req      : in  std_ulogic;
    we       : in  std_ulogic;
    bank     : in  bank_t;
    row      : in  natural range 0 to 2 ** ROW_BITS - 1;
    col      : in  natural range 0 to 2 ** COL_BITS - 1;
    wdata    : in  data_t;
    rdata    : out data_t;
    rd_valid : out std_ulogic;
    busy     : out std_ulogic;
    -- SDRAM pins
    pins     : out pins_t;
    ba       : out bank_t;
    addr     : out natural;
    dq_out   : out data_t;
    dq_in    : in  data_t;
    refreshes : out natural
  );
end entity sdram_ctrl;

architecture rtl of sdram_ctrl is
  constant RCD  : natural := cycles(TIMING.t_rcd, CLK_PERIOD);
  constant RP   : natural := cycles(TIMING.t_rp, CLK_PERIOD);
  constant RAS  : natural := cycles(TIMING.t_ras, CLK_PERIOD);
  constant WR   : natural := cycles(TIMING.t_wr, CLK_PERIOD);
  constant RFC  : natural := cycles(TIMING.t_rfc, CLK_PERIOD);
  -- Refresh a little early so that a request in progress cannot push the
  -- refresh past its interval.
  constant REFI : natural := TIMING.t_refi / CLK_PERIOD - 16;

  type state_t is (s_idle, s_close, s_open, s_access, s_refresh, s_wait);

  signal state       : state_t := s_idle;
  signal after_wait  : state_t := s_idle;
  signal wait_count  : natural := 0;
  signal open_valid  : boolean := false;
  signal open_bank   : bank_t := 0;
  signal open_row    : natural := 0;
  signal since_act   : natural := 0;
  signal since_wr    : natural := 0;
  signal since_ref   : natural := 0;
  signal pending_ref : boolean := false;
  signal read_pipe   : std_ulogic_vector(1 to CAS_CYCLES) := (others => '0');
  signal ref_count   : natural := 0;
  -- The accepted request, held until it is served.
  signal q_valid     : boolean := false;
  signal q_we        : std_ulogic := '0';
  signal q_bank      : bank_t := 0;
  signal q_row       : natural := 0;
  signal q_col       : natural := 0;
  signal q_wdata     : data_t := (others => '0');
begin
  assert RCD > 0 and RP > 0 and REFI > RFC + RAS + RP
    report "clock period " & time'image(CLK_PERIOD) & " is too slow for the timing"
    severity failure;

  busy      <= '0' when state = s_idle and not pending_ref and not q_valid else '1';
  refreshes <= ref_count;

  control : process (clk) is
    procedure issue(constant c : in sdram_cmd_t) is
    begin
      pins <= PIN_TABLE(c);
    end procedure issue;

    procedure pause(constant n : in natural; constant next_state : in state_t) is
    begin
      wait_count <= n;
      after_wait <= next_state;
      state      <= s_wait;
    end procedure pause;
  begin
    if rising_edge(clk) then
      issue(cmd_nop);
      since_act <= since_act + 1;
      since_wr  <= since_wr + 1;
      since_ref <= since_ref + 1;
      read_pipe <= '0' & read_pipe(1 to CAS_CYCLES - 1);
      rd_valid  <= read_pipe(CAS_CYCLES);
      if read_pipe(CAS_CYCLES) = '1' then
        rdata <= dq_in;
      end if;
      if since_ref >= REFI then
        pending_ref <= true;
      end if;
      if req = '1' and not q_valid then
        q_valid <= true;
        q_we    <= we;
        q_bank  <= bank;
        q_row   <= row;
        q_col   <= col;
        q_wdata <= wdata;
      end if;
      if rst = '1' then
        state       <= s_idle;
        open_valid  <= false;
        q_valid     <= false;
        pending_ref <= false;
        since_ref   <= 0;
        since_act   <= RAS;
        since_wr    <= WR;
      else
        case state is
          when s_idle =>
            if pending_ref then
              if open_valid then
                state <= s_close;
                after_wait <= s_refresh;
              else
                state <= s_refresh;
              end if;
            elsif q_valid then
              if open_valid and open_bank = q_bank and open_row = q_row then
                state <= s_access;
              elsif open_valid then
                state <= s_close;
                after_wait <= s_open;
              else
                state <= s_open;
              end if;
            end if;

          when s_close =>
            if since_act >= RAS and since_wr >= WR then
              issue(cmd_pre);
              ba   <= open_bank;
              addr <= 0;
              open_valid <= false;
              pause(RP - 1, after_wait);
            end if;

          when s_open =>
            issue(cmd_act);
            ba   <= q_bank;
            addr <= q_row;
            open_valid <= true;
            open_bank  <= q_bank;
            open_row   <= q_row;
            since_act  <= 1;
            pause(RCD - 1, s_access);

          when s_access =>
            ba   <= q_bank;
            addr <= q_col;
            q_valid <= false;
            if q_we = '1' then
              issue(cmd_wr);
              dq_out   <= q_wdata;
              since_wr <= 1;
            else
              issue(cmd_rd);
              read_pipe(1) <= '1';
            end if;
            state <= s_idle;

          when s_refresh =>
            issue(cmd_ref);
            pending_ref <= false;
            since_ref   <= 1;
            ref_count   <= ref_count + 1;
            pause(RFC - 1, s_idle);

          when s_wait =>
            if wait_count <= 1 then
              state <= after_wait;
            else
              wait_count <= wait_count - 1;
            end if;
        end case;
      end if;
    end if;
  end process control;
end architecture rtl;
