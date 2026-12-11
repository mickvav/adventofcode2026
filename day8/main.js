const fs = require('node:fs');

function build(seed, maxlength) {
  	res = seed;
	n = 1;
	while(res.length < maxlength) {
		pluk = res.substring(n-1,n+n-1).split('').reverse().join('');
		res += pluk;
		n += 1;
//		console.log(n, " ", res.length," " , seed.length + (n*(n-1)/2), " ", res );
	}
	return [n,res];
};


//
// Idea - recursive search. We receive a position
//        to determine letters from, current depth and 
//        return their origin. (nb - received and returned
//        positions counting from 0)
//
//        If they are beyond the range of current depth - 
//        call our self recursively
nmax = 0;
function recsearch(p, seed, n) {
	var currentlength = seed.length + (n*(n-1)/2);
	var pn = p;
	//console.log("r[",n,"] Entry: ", " p=",p, " cl=",currentlength, " prevlen=", previouslength);
	if (p>=currentlength) {
		pn = recsearch(p,seed,n+1);
	//	console.log("r[",n,"] Got:  pn=", pn);
	//} else {
	//	console.log("r[",n,"] Keep: pn=", pn);
	};
	var previouslength = currentlength - (n-1);
	if (n > nmax) {
		nmax = n;
	};
	if (pn < previouslength) {
	//	console.log("r[",n,"] Ret1 ", pn, "<", previouslength);
		return pn;
	};
	// Here pn is reliably inside the appended pluk
	
	var dp = (currentlength - 1) - pn; // index in pluk 
	pn = (n-2) + dp;
	//console.log("r[",n,"] Ret2 ", pn, " dp ", dp);
	return pn;
};

function stacksearch(initialp, seed, initialn) {
	var stack  = [];
	var n = initialn;
	var p = initialp;
	stack.push([p,n]);
	var i = 0;
	while (1==1) {
	[p,n] = stack.pop();
	var currentlength = seed.length + (n*(n-1)/2);
	var pn = p;
	//console.log("s[",n,"] Entry: ", " p=",p, " cl=",currentlength, " prevlen=", previouslength);
	if (p>=currentlength) {
		stack.push([p, n]);
		stack.push([p, n+1]);
	//	console.log("s[",n,"] Got:  pn=", pn);
		continue;
		// pn = recsearch(p,seed,n+1);
	//} else {
	//	console.log("s[",n,"] Keep: pn=", pn);
	};
	var previouslength = currentlength - (n-1);
	if (n > nmax) {
		nmax = n;
	};
	if (pn < previouslength) {
	//	console.log("s[",n,"] Ret1 ", pn, "<", previouslength);
		if (stack.length == 0) {
		   return pn;
		};
		stack.push([pn,n-1]);
		continue;
	};
	// Here pn is reliably inside the appended pluk
	
	var dp = (currentlength - 1) - pn; // index in pluk 
	pn = (n-2) + dp;
	//console.log("s[",n,"] Ret2 ", pn, " dp ", dp);
	
	if (pn < seed.length) {
	//	console.log("s[",n,"] !");
		return pn
	};
	stack.push([pn, n-1]);
	}
};





fs.readFile('input.txt', 'utf8', (err, data) => {
  if (err) {
    console.error(err);
    return;
  }
  lines = data.split("\n");
  seed = lines[0].split(" ")[1];
  start = parseInt(lines[1].split(" ")[2]);
  length = parseInt(lines[2].split(" ")[2]);
  console.log(seed);
  console.log(start);
  console.log(length);
  const [resn, rv] = build(seed, start + length);
  //console.log(rv +  "\n\n");
  console.log(rv.substring(start-1,start+length-1));
  rvc = "";
  const [intermn, intermrv] = build(seed, 100);
  for(i=0; i < length; i++) {
	pn1 = recsearch(start + i - 1, seed, 1);
	pn = stacksearch(start + i - 1, seed, 1);
	console.log("recursive: ", pn1, " stack: ", pn);
	rvc += seed[pn];
	//rvc += intermrv[pn];
  };
  console.log(rvc);
  rvc = "";
  for(i=0; i < length; i++) {
	pn = stacksearch(100000000000000 + start + i - 1, seed, 1);
	console.log(".");
	rvc += seed[pn];
  };
  console.log(rvc);
});
