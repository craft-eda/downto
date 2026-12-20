library xbar_ctx;
context xbar_ctx.xbar_context;

entity ring_queue is
  generic (DEPTH : positive);
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    in_flit   : in  flit_t;
    out_ready : in  std_ulogic;
    out_valid : out std_ulogic;
    out_flit  : out flit_t;
    full      : out std_ulogic
  );
end entity ring_queue;

architecture rtl of ring_queue is
  package flit_fifo is new work.generic_fifo_pkg
    generic map (element_t => flit_t, DEPTH => DEPTH, FILL => IDLE_FLIT);
  use flit_fifo.all;
  signal q : fifo_t := EMPTY_FIFO;
begin
  queue : process (clk) is
    variable next_q : fifo_t;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        q <= EMPTY_FIFO;
      else
        next_q := q;
        if out_ready = '1' then
          next_q := pop(next_q);
        end if;
        if in_valid = '1' then
          next_q := push(next_q, in_flit);
        end if;
        q <= next_q;
      end if;
    end if;
  end process queue;

  out_valid <= '0' when is_empty(q) else '1';
  out_flit  <= peek(q);
  full      <= '1' when is_full(q) else '0';
end architecture rtl;

library xbar_ctx;
context xbar_ctx.xbar_context;

entity out_queue is
  generic (DEPTH : natural := 4);
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    in_flit   : in  flit_t;
    out_ready : in  std_ulogic;
    out_valid : out std_ulogic;
    out_flit  : out flit_t;
    full      : out std_ulogic
  );
end entity out_queue;

architecture rtl of out_queue is
begin
  storage : if passthrough : DEPTH = 0 generate
    out_valid <= in_valid;
    out_flit  <= in_flit;
    full      <= not out_ready;
  elsif single : DEPTH = 1 generate
    signal held  : flit_t := IDLE_FLIT;
    signal valid : std_ulogic := '0';
  begin
    hold : process (clk) is
    begin
      if rising_edge(clk) then
        if rst = '1' then
          valid <= '0';
        elsif valid = '0' or out_ready = '1' then
          valid <= in_valid;
          held  <= in_flit;
        end if;
      end if;
    end process hold;
    out_valid <= valid;
    out_flit  <= held;
    full      <= valid and not out_ready;
  else ring : generate
    fifo : entity work.ring_queue
      generic map (DEPTH => DEPTH)
      port map (clk => clk, rst => rst, in_valid => in_valid, in_flit => in_flit,
                out_ready => out_ready, out_valid => out_valid, out_flit => out_flit, full => full);
  end generate storage;
end architecture rtl;
