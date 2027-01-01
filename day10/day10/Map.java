package day10;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.PriorityQueue;
import java.util.Comparator;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.function.ToDoubleFunction;
import java.lang.ArrayIndexOutOfBoundsException;

public class Map {
	private char [][] grid;
	private int [][] wave;
	private int cols;
	private int rows;
	public Map(List<String> lines) {
		this.grid = new char[lines.size()][];	
		this.wave = new int[lines.size()][];
		for (int row=0; row<lines.size(); row++) {
			this.grid[row] = lines.get(row).toCharArray();
			int l = this.grid[row].length;
			this.wave[row] = new int[l];
			for (int col=0; col<l; col++) {
				this.wave[row][col] = 0;
			}
		}
		this.rows = lines.size();
		this.cols = this.grid[0].length;
	}

	private boolean IsFinalState(State s) {
		Iterator<Point> pi = s.points().iterator();
		while(pi.hasNext()) {
			Point p = pi.next();
			int row = p.row();
			int col = p.col();
			if (this.grid[row][col] != 'S') {
				return false;
			};
		};
		return true;
	}
	public boolean HasFinalState(HashSet<State> ss) {
		Iterator<State> si = ss.iterator();
		while(si.hasNext()) {
			State s = si.next();
			if (this.IsFinalState(s)) {
				return true;
			};
		};
		return false;
	};
	
	public State InitialState() {
		List<Point> pts = new ArrayList<>();
		for(int row = 0; row < this.grid.length; row ++)
			for( int col = 0; col< this.grid[row].length; col++) 
				if (this.grid[row][col] == '@') {
					pts.add(new Point(row, col));
				}
		return new State(pts, this.rows, this.cols);
					
	};

	private State[]  Nbr2(State s) {
		List<State> res = new ArrayList<>();
		// ^
                boolean has = false;
		Iterator<Point> pi = s.points().iterator();
		float sc = this.StateCost(s);
		try {
		while(pi.hasNext()) {
			Point p = pi.next();
			int row = p.row();
			int col = p.col();
			if (row > 0 && this.grid[row-1][col] != '#') {
				has = true;
				break;
			};
		}
		} catch (ArrayIndexOutOfBoundsException e) {
			System.out.printf("Out of bounds");
			s.Print();
			throw e;	
		}
		if (has) {
			List<Point> pts = new ArrayList<>();
			pi = s.points().iterator();
			while(pi.hasNext()) {
				Point p = pi.next();
				int row = p.row();
				int col = p.col();
				if (row > 0 && this.grid[row-1][col] != '#') {
					pts.add(new Point(row-1, col));	
				} else {
					pts.add(p);	
				}
			};
			
			State ns = new State(pts, this.rows, this.cols);
			if (this.StateCost(ns) <= sc*this.StateCoeff(ns)) {
				res.add(ns);
			};
		};
		// <
                has = false;
		pi = s.points().iterator();
		while(pi.hasNext()) {
			Point p = pi.next();
			int row = p.row();
			int col = p.col();
			if (col > 0 && this.grid[row][col-1] != '#') {
				has = true;
				break;
			};
		}
		if (has) {
			List<Point> pts = new ArrayList<>();
			pi = s.points().iterator();
			while(pi.hasNext()) {
				Point p = pi.next();
				int row = p.row();
				int col = p.col();
				if (col > 0 && this.grid[row][col-1] != '#') {
					pts.add(new Point(row, col-1));	
				} else {
					pts.add(new Point(row, col));	
				}
			};
			State ns = new State(pts, this.rows, this.cols);
			if (this.StateCost(ns) <= sc*this.StateCoeff(ns)) {
				res.add(ns);
			};
		};
		// v
                has = false;
		pi = s.points().iterator();
		while(pi.hasNext()) {
			Point p = pi.next();
			int row = p.row();
			int col = p.col();
			if (row < this.grid.length - 1 && this.grid[row+1][col] != '#') {
				has = true;
				break;
			};
		}
		if (has) {
			List<Point> pts = new ArrayList<>();
			pi = s.points().iterator();
			while(pi.hasNext()) {
				Point p = pi.next();
				int row = p.row();
				int col = p.col();
				if (row < this.grid.length - 1 && this.grid[row+1][col] != '#') {
					pts.add(new Point(row+1, col));	
				} else {
					pts.add(new Point(row, col));	
				}
			};
			State ns = new State(pts, this.rows, this.cols);
			if (this.StateCost(ns) <= sc*this.StateCoeff(ns)) {
				res.add(ns);
			};
		};
		// >
                has = false;
		pi = s.points().iterator();
		while(pi.hasNext()) {
			Point p = pi.next();
			int row = p.row();
			int col = p.col();
			if (col < this.grid[row].length - 1 && this.grid[row][col+1] != '#') {
				has = true;
				break;
			};
		}
		if (has) {
			List<Point> pts = new ArrayList<>();
			pi = s.points().iterator();
			while(pi.hasNext()) {
				Point p = pi.next();
				int row = p.row();
				int col = p.col();
				if (col < this.grid[row].length && this.grid[row][col+1] != '#') {
					pts.add(new Point(row, col+1));	
				} else {
					pts.add(new Point(row, col));	
				}
			};
			State ns = new State(pts, this.rows, this.cols);
			if (this.StateCost(ns) <= sc*this.StateCoeff(ns)) {
				res.add(ns);
			};
		};
		return res.toArray(new State[0]);
	}

	private float StateCost(State s) {
		Iterator<Point> pi = s.points().iterator();
		int sw = 0;
		int nw = 0;
		while(pi.hasNext()) {
			Point p = pi.next();
			int w = this.wave[p.row()][p.col()];
			/*if (w>maxw) {
				maxw = w;
			};*/
			sw += w;
			nw += 1;
		};

		return (float)sw/(float)nw;
	}

	private float StateCoeff(State s) {
		int L = s.points().size();
		float c = this.StateCost(s);
		if (L > 3) {
			return 1f + (float)L/c;
		};
		return 1.0f;
	};
	
	record Scored<T>(double score, T item) {};
	
	static <T> HashSet<T> bottomFraction(
		Set<T> source, 
		double fraction, 
		int minKeep,
		ToDoubleFunction<T> metric		
	) {
		int n = source.size();
		int k = (int) Math.max(minKeep, Math.ceil(n * fraction));
		if (k <= 0) return new HashSet<>();
		if (k >= n) return new HashSet<>(source);

		// Max-heap: head is the *largest* (worst) among the bottom-k kept so far
		PriorityQueue<Scored<T>> heap = new PriorityQueue<>(
		        k,
	        	Comparator.<Scored<T>>comparingDouble(Scored::score).reversed()
    		);

		for (T item : source) {
		        double score = metric.applyAsDouble(item);
		        if (heap.size() < k) {
			            heap.offer(new Scored<>(score, item));
		        } else if (score < heap.peek().score()) {
		            heap.poll();
		            heap.offer(new Scored<>(score, item));
	        	}
    		}
	

		HashSet<T> result = new HashSet<>((int) Math.ceil(k / 0.75f));
		for (Scored<T> entry : heap) {
		        result.add(entry.item());
		}
		return result;

	}	
	
	private Point[]  Nbr(int row, int col) {
		List<Point> res = new ArrayList<>();
		if (row > 0 && this.grid[row-1][col] != '#' && this.wave[row-1][col] == 0) {
			res.add(new Point(row-1, col));
		};
		if (row < this.grid.length - 1 && this.grid[row+1][col] != '#' && this.wave[row+1][col] == 0) {
			res.add(new Point(row+1, col));
		};
		if (col > 0 && this.grid[row][col - 1] != '#' && this.wave[row][col - 1] == 0) {
			res.add(new Point(row, col - 1));
		};
		if (col < this.grid[row].length - 1 && this.grid[row][col+1] != '#' && this.wave[row][col+1] == 0) {
			res.add(new Point(row, col + 1));
		};
		return res.toArray(new Point[0]);
	};
	
	public void RunWave() {
		List<Point> wave = new ArrayList<>();
		List<Point> nextwave = new ArrayList<>();
		for (int row = 0; row<this.grid.length; row ++ ){
			for (int col = 0; col<this.grid[row].length; col ++) {
				if (this.grid[row][col] == 'S' ) {
					this.wave[row][col] = 1;
					wave.add(new Point(row, col));
				}
			};
		};
		int cp = 1;

		while (wave.size() > 0) {
			cp = cp + 1;
			Iterator<Point> wi = wave.iterator();
			while (wi.hasNext()) {
				Point th = wi.next();
				Point[] nbrs = this.Nbr(th.row(), th.col());
				for(int inbr = 0; inbr < nbrs.length; inbr ++) {
					nextwave.add(nbrs[inbr]);
					this.wave[nbrs[inbr].row()][nbrs[inbr].col()] = cp;
				};
			};
			List<Point> tmp = wave;
			wave=nextwave;
			nextwave = tmp;
			nextwave.clear();
		};
	}
	public long Metric() {
		this.RunWave();
		long result = 0;
		for (int row = 0; row<this.grid.length; row ++ ){
			for (int col = 0; col<this.grid[row].length; col ++) {
				if (this.grid[row][col] == '@' ) {
					result = result + (this.wave[row][col] - 1);
				};
			};
		};
		return result;
	}
	

	public long Metric2() {
		HashSet<State> wave = new HashSet<>();
		HashSet<State> nextwave = new HashSet<>();
		HashSet<State> previouswave = new HashSet<>();
		wave.add(this.InitialState());
		long cp = 0;
		ToDoubleFunction<State> heuristic = s -> (double)this.StateCost(s);

		while (wave.size() > 0 && !HasFinalState(wave)) {
			cp = cp + 1;
			Iterator<State> wi = wave.iterator();
			while (wi.hasNext()) {
				State th = wi.next();
				State[] nbrs = this.Nbr2(th);
				for(int inbr = 0; inbr < nbrs.length; inbr ++) {
					if (!previouswave.contains(nbrs[inbr])) {
						nextwave.add(nbrs[inbr]);
					};
				};
			};
			nextwave = this.bottomFraction(nextwave, 0.20, 100000, heuristic);
			HashSet<State> tmp = wave;
			wave=nextwave;
			nextwave = previouswave;
			nextwave.clear();
			previouswave = tmp;
			System.out.printf("%d %d%n", cp, wave.size());
		};
		return cp;
	}

	
	public void Print() {
		
		System.out.println("===");
		for (int row = 0; row<grid.length; row++) {
			System.out.println(String.valueOf(grid[row]));
		}
		System.out.println("---");
	}
	
}
