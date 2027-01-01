package day10;
import java.util.List;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.Objects;

public final class State {
	private long rowdata;
	private long coldata;
	private long rowdata1;
	private long coldata1;
	
        public State(List<Point> points, int rows, int cols) {
		// 13 + 2 == 15 bytes 
//		this.rowdata = rows;
//		this.coldata = cols;
		this.rowdata = 0;
		this.coldata = 0;
		this.rowdata1 = 0;
		this.coldata1 = 0;
		long i = 0;
		Iterator<Point> pi = points.iterator();
		while(pi.hasNext()) {
			Point p = pi.next();
			long row = p.row();
			long col = p.col();
			if (i < 8) {
				this.rowdata = this.rowdata | (row << (i*8L));
				this.coldata = this.coldata | (col << (i*8L));
			} else {
				this.rowdata1 = this.rowdata1 | (row << ((i-8L)*8L));
				this.coldata1 = this.coldata1 | (col << ((i-8L)*8L));
			}
			i = i + 1;
		}

	}

	public State(long rowdata, long coldata) {
		this.rowdata = rowdata;
		this.coldata = coldata;
	};
	@Override
    	public int hashCode() {
        	return Objects.hash(rowdata, coldata, rowdata1, coldata1);
    	}
	@Override
    	public boolean equals(Object o) {
        	if (this == o) return true;
        	if (!(o instanceof State other)) return false;
        	return rowdata == other.rowdata
            		&& coldata == other.coldata;
	}
	public void Print() {
		System.out.printf("State: 0x%08X 0x%08X %n", this.rowdata, this.coldata);
	}

	public List<Point> points() {
		ArrayList<Point> res = new ArrayList<>();
		long rd = this.rowdata;
		long cd = this.coldata;
	//	rd = rd >> 8;
	//	cd = cd >> 8;
		while (rd != 0 && cd != 0) {
			
			long row = rd & 0xffL;
			long col = cd & 0xffL;
			
			res.add(new Point((int)row, (int)col));
			rd = rd >> 8L;
			cd = cd >> 8L;
		};
		rd = this.rowdata1;
		cd = this.coldata1;
	//	rd = rd >> 8;
	//	cd = cd >> 8;
		while (rd != 0 && cd != 0) {
			
			long row = rd & 0xffL;
			long col = cd & 0xffL;
			
			res.add(new Point((int)row, (int)col));
			rd = rd >> 8L;
			cd = cd >> 8L;
		};
		return res;
	}
}
