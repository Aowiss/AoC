TESTDATA = "result.txt"


import math
def sol(data):

    
    newdata = data.split()
    
    datatoint = [int(s) for s in newdata]
    countrepeat2 = { s:(datatoint.count(s)) for s in datatoint}

    sort = {k: v for k,v in sorted(countrepeat2.items(), key = lambda item: item[1])}

    tolist = [k for k,v  in sort.items()]

    top3 = tolist[::-1][0:3]
    bottom3 = tolist[0:3]

    result = math.prod(bottom3)
 
    return result




    

    







if __name__  == '__main__':
    with open(TESTDATA, encoding = 'utf-8') as file:
        print(sol(file.read()))