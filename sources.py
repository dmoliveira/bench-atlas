UCI = "https://archive.ics.uci.edu/static/public/"
FASHION = "https://raw.githubusercontent.com/zalandoresearch/fashion-mnist/master/data/fashion/"
urls = {
    "concrete.zip": UCI + "165/concrete+compressive+strength.zip",
    "bank.zip": UCI + "222/bank+marketing.zip",
    "bike.zip": UCI + "275/bike+sharing+dataset.zip",
    "movies.zip": "https://files.grouplens.org/datasets/movielens/ml-100k.zip",
    **{
        s + "-" + t + ".gz": FASHION + s + "-" + t + ".gz"
        for s in ("train", "t10k")
        for t in ("images-idx3-ubyte", "labels-idx1-ubyte")
    },
}
urls.update(
    {
        "cover.zip": UCI + "31/covertype.zip",
        "fraud.zip": "https://www.kaggle.com/api/v1/datasets/download/mlg-ulb/creditcardfraud",
    }
)
urls["housing.csv"] = (
    "https://raw.githubusercontent.com/ageron/handson-ml2/master/datasets/housing/housing.csv"
)
